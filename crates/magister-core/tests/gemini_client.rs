use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};
use tempfile::TempDir;

use magister_core::gemini::{
    parse_api_key_from_env_contents, resolve_gemini_api_key, GeminiClient, GeminiTransport,
    GenerateTextRequest, ImagePayload, OcrImportRequest, ReqwestTransport, TransportFuture,
    TransportRequest,
};
use magister_core::text_ops::create_document_from_raw;
use magister_core::MagisterError;

struct MockGeminiTransport<F> {
    expected_api_key: &'static str,
    calls: AtomicUsize,
    responder: F,
}

impl<F> MockGeminiTransport<F>
where
    F: Fn(usize, TransportRequest) -> (u16, String) + Send + Sync,
{
    fn new(expected_api_key: &'static str, responder: F) -> Arc<Self> {
        Arc::new(Self {
            expected_api_key,
            calls: AtomicUsize::new(0),
            responder,
        })
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl<F> GeminiTransport for MockGeminiTransport<F>
where
    F: Fn(usize, TransportRequest) -> (u16, String) + Send + Sync,
{
    fn send_generate<'a>(&'a self, req: TransportRequest) -> TransportFuture<'a> {
        assert_eq!(req.api_key, self.expected_api_key);
        assert!(
            !req.endpoint.contains(self.expected_api_key),
            "API key must never appear in URL: {}",
            req.endpoint
        );
        let idx = self.calls.fetch_add(1, Ordering::SeqCst);
        let (status, body) = (self.responder)(idx, req);
        Box::pin(async move { Ok((status, body)) })
    }
}

fn wrap_gemini_candidate(inner_json: &Value) -> String {
    json!({
        "candidates": [
            {
                "content": {
                    "parts": [
                        { "text": inner_json.to_string() }
                    ]
                }
            }
        ]
    })
    .to_string()
}

#[test]
fn api_key_parser_and_reqwest_header_security_are_verified() {
    assert_eq!(
        parse_api_key_from_env_contents("# comment\nGEMINI_API_KEY = \"AIzaSyTest123\" \n"),
        Some("AIzaSyTest123".to_string())
    );
    assert_eq!(
        parse_api_key_from_env_contents("export GEMINI_API_KEY='AIzaSyExported'\n"),
        Some("AIzaSyExported".to_string())
    );
    assert_eq!(
        parse_api_key_from_env_contents("AIzaSyRawKey987654\n"),
        Some("AIzaSyRawKey987654".to_string())
    );
    assert_eq!(parse_api_key_from_env_contents("OTHER_VAR=abc"), None);

    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join(".env.local"), "AIzaSyFromLocalFile42").unwrap();
    if std::env::var("GEMINI_API_KEY").is_err() {
        assert_eq!(
            resolve_gemini_api_key(Some(tmp.path())),
            Some("AIzaSyFromLocalFile42".to_string())
        );
    }

    // Vérifie que `Debug` masque la clé
    let client = GeminiClient::with_api_key("AIzaSySecretDoNotPrint").unwrap();
    let dbg_str = format!("{client:?}");
    assert!(!dbg_str.contains("AIzaSySecretDoNotPrint"));
    assert!(dbg_str.contains("[REDACTED]"));

    // Vérifie que `ReqwestTransport::build_request` place la clé dans `x-goog-api-key` marqué `sensitive`
    // et jamais dans l'URL
    let transport = ReqwestTransport::new().unwrap();
    let http_req = transport
        .build_request(&TransportRequest {
            endpoint: "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent".to_string(),
            api_key: "AIzaSySuperSecret".to_string(),
            payload: json!({"test": true}),
        })
        .unwrap();

    assert_eq!(http_req.method(), reqwest::Method::POST);
    assert!(!http_req.url().as_str().contains("AIzaSySuperSecret"));
    let header_val = http_req
        .headers()
        .get("x-goog-api-key")
        .expect("x-goog-api-key header present");
    assert_eq!(header_val, "AIzaSySuperSecret");
    assert!(header_val.is_sensitive());
}

#[tokio::test]
async fn generate_text_and_continue_text_work_end_to_end() {
    let mock = MockGeminiTransport::new("AIzaSyMockKey1", |call_idx, req| {
        assert_eq!(
            req.payload["generationConfig"]["responseMimeType"],
            "application/json"
        );
        assert!(req.endpoint.ends_with("/models/gemini-2.5-flash:generateContent"));

        if call_idx == 0 {
            let generated = json!({
                "title": "De Vulpe et Uva",
                "author": "Phaedrus (Gemini)",
                "sourceLanguage": "Latin",
                "targetLanguage": "French",
                "hasInterlinear": true,
                "content": [
                    {
                        "type": "paragraph",
                        "tokens": [
                            { "w": "Fame", "t": "Par la faim" },
                            { "w": "coacta", "t": "poussé" },
                            { "w": "vulpes", "t": "le renard" }
                        ]
                    }
                ]
            });
            (200, wrap_gemini_candidate(&generated))
        } else {
            let prompt_sent = req.payload["contents"][0]["parts"][0]["text"]
                .as_str()
                .unwrap_or_default();
            assert!(prompt_sent.contains("Fame coacta vulpes"));

            let continuation = json!({
                "title": "Continuatio",
                "author": "Gemini",
                "sourceLanguage": "Latin",
                "targetLanguage": "French",
                "hasInterlinear": true,
                "content": [
                    {
                        "type": "paragraph",
                        "tokens": [
                            { "w": "alta", "t": "haute" },
                            { "w": "in", "t": "dans" },
                            { "w": "vinea", "t": "la vigne" },
                            { "w": "uvam", "t": "une grappe" },
                            { "w": "petebat.", "t": "cherchait à atteindre." }
                        ]
                    }
                ]
            });
            (200, wrap_gemini_candidate(&continuation))
        }
    });

    let client = GeminiClient::with_transport("AIzaSyMockKey1", mock.clone()).unwrap();

    let initial_doc = client
        .generate_text(&GenerateTextRequest {
            prompt: "Une fable sur le renard et les raisins".to_string(),
            source_language: "lat".to_string(),
            target_language: "fra".to_string(),
            with_interlinear: true,
        })
        .await
        .expect("generate initial text");

    assert_eq!(initial_doc.title, "De Vulpe et Uva");
    assert_eq!(initial_doc.word_count, 3);
    assert!(initial_doc.has_interlinear);

    let continued_doc = client
        .continue_text(&initial_doc)
        .await
        .expect("continue text");

    assert_eq!(continued_doc.id, initial_doc.id);
    assert_eq!(continued_doc.title, "De Vulpe et Uva");
    assert_eq!(continued_doc.content.len(), 2);
    assert_eq!(continued_doc.word_count, 8);
    assert_eq!(mock.call_count(), 2);
}

#[tokio::test]
async fn generate_glosses_batches_paragraphs_and_resynchronizes_punctuation() {
    let mock = MockGeminiTransport::new("AIzaSyMockKey2", |call_idx, _req| {
        if call_idx == 0 {
            // Simule une omission du token isolé "·" par le LLM :
            // `align_glosses_to_tokens` doit resynchroniser "σοφός" -> "sapiens" sans décalage !
            let batch1 = json!([
                { "w": "Ὁ", "t": "hic" },
                { "w": "ἀνὴρ", "t": "vir" },
                { "w": "λέγει", "t": "dicit" },
                { "w": "σοφός", "t": "sapiens" },
                { "w": "ἐστιν.", "t": "est." }
            ]);
            (200, wrap_gemini_candidate(&batch1))
        } else {
            let batch2 = json!([
                { "w": "Καὶ", "t": "et" },
                { "w": "πάντες", "t": "omnes" },
                { "w": "αὐτὸν", "t": "eum" },
                { "w": "ἀκούουσιν", "t": "audiunt" },
                { "w": "ἡδέως", "t": "libenter" },
                { "w": ";", "t": "" }
            ]);
            (200, wrap_gemini_candidate(&batch2))
        }
    });

    let raw_doc = create_document_from_raw(
        "Dialogus",
        "Plato",
        "grc",
        "lat",
        "Ὁ ἀνὴρ λέγει · σοφός ἐστιν.\n\nΚαὶ πάντες αὐτὸν ἀκούουσιν ἡδέως ;",
    )
    .unwrap();
    assert!(!raw_doc.has_interlinear);

    let client = GeminiClient::with_transport("AIzaSyMockKey2", mock.clone())
        .unwrap()
        .with_max_tokens_per_gloss_batch(10);

    let glossed_doc = client
        .generate_glosses_for_document(&raw_doc, Some("lat"))
        .await
        .expect("gloss document in 2 batches");

    assert_eq!(mock.call_count(), 2);
    assert!(glossed_doc.has_interlinear);
    assert_eq!(glossed_doc.content.len(), 2);

    let p1 = &glossed_doc.content[0].tokens;
    assert_eq!(p1[3].w, "·");
    assert_eq!(p1[3].t, None);
    assert_eq!(p1[4].w, "σοφός");
    assert_eq!(p1[4].t.as_deref(), Some("sapiens"));
    assert_eq!(p1[5].w, "ἐστιν.");
    assert_eq!(p1[5].t.as_deref(), Some("est."));

    let p2 = &glossed_doc.content[1].tokens;
    assert_eq!(p2[4].w, "ἡδέως");
    assert_eq!(p2[4].t.as_deref(), Some("libenter"));
    assert_eq!(p2[5].w, ";");
    assert_eq!(p2[5].t, None);
}

#[tokio::test]
async fn gemini_http_error_surfaces_structured_status_and_message() {
    let mock = MockGeminiTransport::new("AIzaSyMockKeyErr", |_idx, _req| {
        (429, r#"{"error":{"message":"Quota exceeded"}}"#.to_string())
    });

    let client = GeminiClient::with_transport("AIzaSyMockKeyErr", mock).unwrap();

    let err = client
        .generate_text(&GenerateTextRequest {
            prompt: "Test".to_string(),
            source_language: "lat".to_string(),
            target_language: "fra".to_string(),
            with_interlinear: false,
        })
        .await
        .expect_err("must return HTTP 429 error");

    match err {
        MagisterError::GeminiApi { status, message } => {
            assert_eq!(status, 429);
            assert!(message.contains("Quota exceeded"));
        }
        other => panic!("Expected GeminiApi error, got {other:?}"),
    }
}

#[tokio::test]
async fn import_text_from_images_sends_multimodal_inline_data_and_builds_single_glossed_text() {
    let tmp = TempDir::new().unwrap();
    let img1_path = tmp.path().join("folio_1r.png");
    let img2_path = tmp.path().join("folio_1v.jpg");
    fs::write(&img1_path, b"\x89PNG\r\n\x1a\nfake_png_page_1").unwrap();
    fs::write(&img2_path, b"\xFF\xD8\xFF\xE0fake_jpeg_page_2").unwrap();

    let p1 = ImagePayload::from_path(&img1_path).expect("load PNG payload");
    let p2 = ImagePayload::from_path(&img2_path).expect("load JPEG payload");
    assert_eq!(p1.mime_type, "image/png");
    assert_eq!(p2.mime_type, "image/jpeg");

    let mock = MockGeminiTransport::new("AIzaSyOcrKey", |call_idx, req| {
        if call_idx == 0 {
            // Étape 1 : requête multimodale contenant les 2 images en base64 + la consigne utilisateur
            let parts = req.payload["contents"][0]["parts"]
                .as_array()
                .expect("parts array");
            assert_eq!(parts.len(), 3, "2 inlineData parts + 1 text prompt part");
            assert_eq!(parts[0]["inlineData"]["mimeType"], "image/png");
            assert_eq!(parts[1]["inlineData"]["mimeType"], "image/jpeg");
            let text_prompt = parts[2]["text"].as_str().unwrap_or_default();
            assert!(text_prompt.contains("Latin"));
            assert!(text_prompt.contains("Ignorer les notes marginales du XVIe siècle"));

            let ocr_resp = json!({
                "title": "Epistulae Morales (Liber I)",
                "author": "L. Annaeus Seneca",
                "paragraphs": [
                    "Ita fac, mi Lucili: vindica te tibi.",
                    "Tempus quod adhuc auferebatur collige et serva."
                ]
            });
            (200, wrap_gemini_candidate(&ocr_resp))
        } else {
            // Étape 2 : génération des gloses interlinéaires en français sur le document unifié
            let gloss_resp = json!([
                { "w": "Ita", "t": "Ainsi" },
                { "w": "fac,", "t": "fais," },
                { "w": "mi", "t": "mon" },
                { "w": "Lucili:", "t": "Lucilius :" },
                { "w": "vindica", "t": "revendique" },
                { "w": "te", "t": "toi" },
                { "w": "tibi.", "t": "pour toi." },
                { "w": "Tempus", "t": "Le temps" },
                { "w": "quod", "t": "qui" },
                { "w": "adhuc", "t": "jusqu'ici" },
                { "w": "auferebatur", "t": "était enlevé" },
                { "w": "collige", "t": "recueille" },
                { "w": "et", "t": "et" },
                { "w": "serva.", "t": "conserve." }
            ]);
            (200, wrap_gemini_candidate(&gloss_resp))
        }
    });

    let client = GeminiClient::with_transport("AIzaSyOcrKey", mock.clone()).unwrap();
    let doc = client
        .import_text_from_images(&OcrImportRequest {
            images: vec![p1, p2],
            source_language: "lat".to_string(),
            target_language: "fra".to_string(),
            custom_instructions: Some(
                "Ignorer les notes marginales du XVIe siècle et résoudre les s longs.".to_string(),
            ),
        })
        .await
        .expect("import single glossed document from 2 photos");

    assert_eq!(mock.call_count(), 2);
    assert_eq!(doc.title, "Epistulae Morales (Liber I)");
    assert_eq!(doc.author, "L. Annaeus Seneca");
    assert_eq!(doc.source_language, "lat");
    assert_eq!(doc.target_language, "fra");
    assert!(doc.has_interlinear);
    assert_eq!(doc.content.len(), 2);
    assert_eq!(doc.word_count, 14);
    assert_eq!(doc.content[0].tokens[4].w, "vindica");
    assert_eq!(doc.content[0].tokens[4].t.as_deref(), Some("revendique"));
    assert_eq!(doc.content[1].tokens[6].w, "serva.");
    assert_eq!(doc.content[1].tokens[6].t.as_deref(), Some("conserve."));
}
