import fs from 'fs';
import path from 'path';

// Helper to get Gemini API key
function getGeminiApiKey(): string {
  if (process.env.GEMINI_API_KEY) {
    return process.env.GEMINI_API_KEY;
  }
  
  // Robust check for user's .env.local file
  try {
    const envPath = path.join(process.cwd(), '.env.local');
    if (fs.existsSync(envPath)) {
      const content = fs.readFileSync(envPath, 'utf-8').trim();
      // Handle either GEMINI_API_KEY=key or key directly
      if (content.includes('GEMINI_API_KEY=')) {
        const match = content.match(/GEMINI_API_KEY=(.+)/);
        if (match && match[1]) {
          return match[1].trim();
        }
      } else if (content.startsWith('AIzaSy')) {
        return content;
      }
    }
  } catch (e) {
    console.error("Error reading API key from .env.local:", e);
  }
  
  return '';
}

// JSON Schema for full text generation
const TEXT_GEN_SCHEMA = {
  type: "OBJECT",
  properties: {
    title: { type: "STRING", description: "Title of the generated text in Latin" },
    author: { type: "STRING", description: "Author name, e.g., 'Gemini Rhetor' or classical author" },
    sourceLanguage: { type: "STRING", description: "Language of the original text, e.g., 'Ancient Greek' or 'Latin'" },
    targetLanguage: { type: "STRING", description: "Language of the interlinear translations, e.g., 'French' or 'English'" },
    hasInterlinear: { type: "BOOLEAN", description: "True if interlinear notes are populated, false otherwise" },
    content: {
      type: "ARRAY",
      items: {
        type: "OBJECT",
        properties: {
          type: { type: "STRING", enum: ["paragraph"] },
          tokens: {
            type: "ARRAY",
            items: {
              type: "OBJECT",
              properties: {
                w: { type: "STRING", description: "Word or punctuation token in the original language" },
                t: { type: "STRING", description: "Translation of this specific word in the target language. Null/empty if no translation is needed or possible." }
              },
              required: ["w"]
            }
          }
        },
        required: ["type", "tokens"]
      }
    }
  },
  required: ["title", "author", "sourceLanguage", "targetLanguage", "hasInterlinear", "content"]
};

// JSON Schema for interlinear gloss generation (array of tokens with translation)
const GLOSS_GEN_SCHEMA = {
  type: "ARRAY",
  items: {
    type: "OBJECT",
    properties: {
      w: { type: "STRING", description: "The original word token exactly as provided" },
      t: { type: "STRING", description: "The interlinear translation/note for this word" }
    },
    required: ["w", "t"]
  }
};

export async function generateTextFromLLM(
  prompt: string,
  sourceLang: string,
  targetLang: string,
  withInterlinear: boolean
): Promise<any> {
  const apiKey = getGeminiApiKey();
  if (!apiKey) {
    throw new Error("Clavis API non inventa est in .env.local.");
  }

  const url = `https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key=${apiKey}`;

  // Construct prompt instructions
  const systemInstruction = `You are a classical language teacher. Your task is to generate a text in '${sourceLang}' based on the user's description.
  If withInterlinear is true, you MUST translate every single word word-by-word (or close idiom-by-idiom) into '${targetLang}' and place it in the 't' field of each token.
  Keep punctuation marks (like commas, periods, semicolons, Greek question marks) attached to their preceding words in 'w' to simplify alignment, or make them separate tokens with no translation in 't'.
  The response must be in JSON matching the exact schema requested.`;

  const userPrompt = `Argumentum textus: "${prompt}"
  Source Language (Original): ${sourceLang}
  Target Language (Gloss/Translation): ${targetLang}
  Generate Interlinear: ${withInterlinear ? "YES" : "NO"}`;

  const body = {
    contents: [
      {
        parts: [
          { text: `${systemInstruction}\n\n${userPrompt}` }
        ]
      }
    ],
    generationConfig: {
      responseMimeType: "application/json",
      responseSchema: TEXT_GEN_SCHEMA
    }
  };

  const response = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body)
  });

  if (!response.ok) {
    const errText = await response.text();
    throw new Error(`Gemini API error: ${response.status} - ${errText}`);
  }

  const data = await response.json();
  const textResponse = data.candidates?.[0]?.content?.parts?.[0]?.text;
  if (!textResponse) {
    throw new Error("Nulla responsio a Gemini accepta est.");
  }

  return JSON.parse(textResponse);
}

export async function generateGlossesForTokens(
  tokens: { w: string; t?: string | null }[],
  sourceLang: string,
  targetLang: string
): Promise<{ w: string; t: string }[]> {
  const apiKey = getGeminiApiKey();
  if (!apiKey) {
    throw new Error("Clavis API non inventa est in .env.local.");
  }

  const url = `https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key=${apiKey}`;

  const wordsList = tokens.map(t => t.w).join(' ');

  const systemInstruction = `You are a helper that creates word-by-word interlinear translations.
  For the given sequence of words in '${sourceLang}', return an array of JSON objects with keys 'w' (the original word, including punctuation) and 't' (the interlinear translation/note in '${targetLang}').
  Keep the array size and order EXACTLY the same as the input words. If a token is pure punctuation, set 't' to an empty string.`;

  const userPrompt = `Translate these tokens word-by-word from ${sourceLang} to ${targetLang}:
  ${JSON.stringify(tokens.map(t => t.w))}`;

  const body = {
    contents: [
      {
        parts: [
          { text: `${systemInstruction}\n\n${userPrompt}` }
        ]
      }
    ],
    generationConfig: {
      responseMimeType: "application/json",
      responseSchema: GLOSS_GEN_SCHEMA
    }
  };

  const response = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body)
  });

  if (!response.ok) {
    const errText = await response.text();
    throw new Error(`Gemini API error: ${response.status} - ${errText}`);
  }

  const data = await response.json();
  const textResponse = data.candidates?.[0]?.content?.parts?.[0]?.text;
  if (!textResponse) {
    throw new Error("Nulla responsio a Gemini accepta est.");
  }

  return JSON.parse(textResponse);
}
