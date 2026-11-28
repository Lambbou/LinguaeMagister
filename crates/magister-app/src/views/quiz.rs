use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, row, scrollable, text,
    vertical_space,
};
use iced::{Alignment, Element, Length};

use magister_core::languages::{conjugation_languages, declension_languages, LanguageInfo};
use magister_core::leitner::{get_question_box, LeitnerState};
use magister_core::{Difficulty, ExerciseKind, GrammarExercise};

use crate::state::QuizSession;
use crate::theme::{
    badge_style, btn_primary, btn_qcm_option, btn_secondary, card_style, leitner_box_badge,
    surface_main, Palette, QcmOptionState, SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD, SERIF_ITALIC,
    SERIF_REGULAR,
};
use crate::Message;

/// Vue interactive partagée pour `Ludus Declinationum` (400 questions) et `Ludus Conjugationum` (500 questions).
pub fn view_quiz<'a>(
    session: &'a QuizSession,
    leitner_state: &'a LeitnerState,
    p: Palette,
) -> Element<'a, Message> {
    let kind = session.kind;
    let (title_str, hint_toggle_open, hint_prefix) = match kind {
        ExerciseKind::Declension => (
            "Ludus Declinationum (Système Leitner)",
            "Monstrare Indicium (Indice déclinaison)",
            "Déclinaison attendue",
        ),
        ExerciseKind::Conjugation => (
            "Ludus Conjugationum (Système Leitner)",
            "Monstrare Indicium (Indice conjugaison)",
            "Conjugaison attendue",
        ),
    };

    // En-tête + Score
    let header = row![
        column![
            text(title_str)
                .font(SERIF_BOLD)
                .size(32)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text("Session de 10 questions choisies selon l'algorithme de répétition espacée.")
                .font(SANS_REGULAR)
                .size(14)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(3),
        horizontal_space(),
        container(
            column![
                text("PUNCTUS")
                    .font(SANS_SEMIBOLD)
                    .size(10)
                    .color(p.text_muted),
                text(format!("{} / 100", session.score))
                    .font(SANS_SEMIBOLD)
                    .size(20)
                    .color(p.accent),
            ]
            .spacing(1)
            .align_x(Alignment::Center),
        )
        .padding([8, 16])
        .style(badge_style(p, true)),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Onglets de sélection de langue
    let langs: Vec<&'static LanguageInfo> = match kind {
        ExerciseKind::Declension => declension_languages().collect(),
        ExerciseKind::Conjugation => conjugation_languages().collect(),
    };

    let lang_buttons: Vec<Element<'a, Message>> = langs
        .into_iter()
        .map(|lang| {
            let is_active = session.language_code.eq_ignore_ascii_case(lang.code);
            let btn = button(
                text(format!("{} {}", lang.flag_emoji, lang.name_french))
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::SelectQuizLanguage(kind, lang.code.to_string()))
            .padding([8, 14]);

            if is_active {
                btn.style(btn_primary(p)).into()
            } else {
                btn.style(btn_secondary(p)).into()
            }
        })
        .collect();

    let lang_bar = row(lang_buttons).spacing(8).wrap();

    // Barre de distribution des 5 boîtes Leitner
    let stats = session.box_stats;
    let leitner_bar = container(
        row![
            text("📦 Boîtes Leitner :")
                .font(SANS_SEMIBOLD)
                .size(13)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
            box_pill(format!("B1 : {}", stats.box1), 1, p),
            box_pill(format!("B2 : {}", stats.box2), 2, p),
            box_pill(format!("B3 : {}", stats.box3), 3, p),
            box_pill(format!("B4 : {}", stats.box4), 4, p),
            box_pill(format!("B5 (Maîtrisé) : {}", stats.box5), 5, p),
            horizontal_space(),
            button(
                text("↺ Nova Sessio")
                    .font(SANS_SEMIBOLD)
                    .size(12)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::RestartQuiz(kind))
            .style(btn_secondary(p))
            .padding([5, 11]),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 16])
    .style(card_style(p, 8.0));

    // Carte principale : Fin de session OU Question courante
    let arena_card: Element<'a, Message> = if session.game_over {
        view_game_over_card(kind, session.score, p)
    } else if let Some(current) = session.current_question() {
        view_question_card(
            session,
            current,
            leitner_state,
            hint_toggle_open,
            hint_prefix,
            p,
        )
    } else {
        container(text("Nullae quaestiones inventae sunt.").size(16))
            .padding(32)
            .style(card_style(p, 12.0))
            .into()
    };

    let content = container(
        column![
            header,
            lang_bar,
            leitner_bar,
            arena_card,
            vertical_space().height(28),
        ]
        .spacing(16)
        .max_width(840),
    )
    .width(Length::Fill)
    .center_x(Length::Fill)
    .padding([30, 32]);

    container(scrollable(content).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(surface_main(p))
        .into()
}

fn view_game_over_card<'a>(kind: ExerciseKind, score: u32, p: Palette) -> Element<'a, Message> {
    let icon = match kind {
        ExerciseKind::Declension => "🏆",
        ExerciseKind::Conjugation => "⚔️",
    };

    container(
        column![
            text(icon).size(44).shaping(text::Shaping::Advanced),
            text("Finis Sessionis! (Session de 10 questions terminée)")
                .font(SERIF_BOLD)
                .size(28)
                .color(p.text_main)
                .shaping(text::Shaping::Advanced),
            text(format!("Score obtenu : {score} / 100 points"))
                .font(SANS_SEMIBOLD)
                .size(18)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            container(
                text(
                    "Les questions réussies ont été promues dans la boîte Leitner supérieure. \
                     Les erreurs sont revenues en Boîte 1 pour révision prioritaire !"
                )
                .font(SANS_REGULAR)
                .size(14)
                .color(p.text_main)
                .shaping(text::Shaping::Advanced),
            )
            .width(Length::Fill)
            .padding(16)
            .style(badge_style(p, true)),
            vertical_space().height(6),
            button(
                text("↺ Nouvelle Session (10 Questions)")
                    .font(SANS_SEMIBOLD)
                    .size(14)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::RestartQuiz(kind))
            .style(btn_primary(p))
            .padding([11, 22]),
        ]
        .spacing(14)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(36)
    .style(card_style(p, 14.0))
    .into()
}

fn view_question_card<'a>(
    session: &'a QuizSession,
    current: &'a GrammarExercise,
    leitner_state: &'a LeitnerState,
    hint_toggle_open: &'static str,
    hint_prefix: &'static str,
    p: Palette,
) -> Element<'a, Message> {
    let kind = session.kind;
    let diff_label = match current.difficulty {
        Difficulty::Beginner => "Tiro (Débutant)",
        Difficulty::Intermediate => "Medius (Intermédiaire)",
        Difficulty::Advanced => "Peritus (Avancé)",
    };

    let current_box = get_question_box(leitner_state, &current.id);
    let total_q = session.round_questions.len().max(1);

    let meta_top = row![
        text(format!(
            "{}  •  {}  •  Lemma : {}",
            current.category, diff_label, current.target_lemma
        ))
        .font(SANS_SEMIBOLD)
        .size(12)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced),
        horizontal_space(),
        box_pill(format!("📦 Boîte {current_box}"), current_box, p),
        text(format!("Quaestio {} / {total_q}", session.current_index + 1))
            .font(SANS_SEMIBOLD)
            .size(12)
            .color(p.text_muted),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Phrase classique à trou rendue mot par mot avec `WrappingRow`
    let sentence_row = view_sentence_with_blank(current, session.show_result, p);

    let translation_line = container(
        text(format!("« {} »", current.sentence_translation))
            .font(SERIF_ITALIC)
            .size(18)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
    )
    .width(Length::Fill)
    .center_x(Length::Fill);

    // Indice grammatical commutable
    let hint_btn_label = if session.show_hint {
        "Occultare Indicium"
    } else {
        hint_toggle_open
    };

    let mut hint_section = column![
        button(
            text(hint_btn_label)
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::ToggleQuizHint(kind))
        .style(btn_secondary(p))
        .padding([5, 12])
    ]
    .spacing(8)
    .align_x(Alignment::Center)
    .width(Length::Fill);

    if session.show_hint {
        hint_section = hint_section.push(
            container(
                text(format!("💡 {hint_prefix} : {}", current.grammatical_target))
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
            )
            .padding([6, 14])
            .style(badge_style(p, true)),
        );
    }

    // Grille QCM 2x2
    let qcm_grid = view_qcm_grid(session, current, p);

    let mut card_col = column![
        meta_top,
        horizontal_rule(1),
        vertical_space().height(6),
        sentence_row,
        translation_line,
        hint_section,
        vertical_space().height(6),
        qcm_grid,
    ]
    .spacing(14)
    .width(Length::Fill);

    // Boîte d'explication grammaticale après réponse
    if session.show_result {
        let is_correct = session.selected_option == Some(current.correct_index);
        let verdict = if is_correct {
            format!(
                "✓ Recte! (+10 puncta — Promotum in Arcam {})",
                session.last_promoted_box.unwrap_or(current_box)
            )
        } else {
            "✕ Erratum — Quaestio in Arcam 1 restituta est.".to_string()
        };

        let next_label = if session.current_index + 1 >= total_q {
            "Videre Finem Sessionis →".to_string()
        } else {
            format!("Proxima Quaestio ({}/{total_q}) →", session.current_index + 2)
        };

        let explanation_box = container(
            column![
                text(verdict)
                    .font(SANS_SEMIBOLD)
                    .size(14)
                    .color(if is_correct { p.success } else { p.danger })
                    .shaping(text::Shaping::Advanced),
                text(format!("Explicatio Grammatica : {}", current.explanation))
                    .font(SANS_REGULAR)
                    .size(14)
                    .color(p.text_main)
                    .shaping(text::Shaping::Advanced),
                row![
                    horizontal_space(),
                    button(
                        text(next_label)
                            .font(SANS_SEMIBOLD)
                            .size(13)
                            .shaping(text::Shaping::Advanced),
                    )
                    .on_press(Message::NextQuizQuestion(kind))
                    .style(btn_primary(p))
                    .padding([9, 18]),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        )
        .width(Length::Fill)
        .padding(18)
        .style(badge_style(p, true));

        card_col = card_col.push(explanation_box);
    }

    container(card_col)
        .width(Length::Fill)
        .padding(28)
        .style(card_style(p, 14.0))
        .into()
}

fn view_sentence_with_blank<'a>(
    current: &'a GrammarExercise,
    show_result: bool,
    p: Palette,
) -> Element<'a, Message> {
    let (before, after) = current.sentence_parts();
    let mut elements: Vec<Element<'a, Message>> = Vec::new();

    for word in before.split_whitespace() {
        elements.push(
            text(word)
                .font(SERIF_REGULAR)
                .size(27)
                .color(p.text_main)
                .shaping(text::Shaping::Advanced)
                .into(),
        );
    }

    let blank_label = if show_result {
        current.correct_option().unwrap_or("____")
    } else {
        "  ____  "
    };

    elements.push(
        container(
            text(blank_label)
                .font(SERIF_BOLD)
                .size(26)
                .color(if show_result { p.success } else { p.accent })
                .shaping(text::Shaping::Advanced),
        )
        .padding([2, 10])
        .style(badge_style(p, true))
        .into(),
    );

    for word in after.split_whitespace() {
        elements.push(
            text(word)
                .font(SERIF_REGULAR)
                .size(27)
                .color(p.text_main)
                .shaping(text::Shaping::Advanced)
                .into(),
        );
    }

    container(row(elements).spacing(8).wrap())
        .width(Length::Fill)
        .center_x(Length::Fill)
        .padding([8, 12])
        .into()
}

fn view_qcm_grid<'a>(
    session: &'a QuizSession,
    current: &'a GrammarExercise,
    p: Palette,
) -> Element<'a, Message> {
    let kind = session.kind;
    let make_opt = |idx: usize| -> Element<'a, Message> {
        let label = current.options.get(idx).map(String::as_str).unwrap_or("");
        let state = if !session.show_result {
            QcmOptionState::Interactive
        } else if idx == current.correct_index {
            QcmOptionState::Correct
        } else if session.selected_option == Some(idx) {
            QcmOptionState::Incorrect
        } else {
            QcmOptionState::NeutralDisabled
        };

        button(
            container(
                text(label)
                    .font(SERIF_BOLD)
                    .size(20)
                    .shaping(text::Shaping::Advanced),
            )
            .width(Length::Fill)
            .center_x(Length::Fill),
        )
        .width(Length::FillPortion(1))
        .padding([14, 16])
        .on_press_maybe((!session.show_result).then_some(Message::AnswerQuiz(kind, idx)))
        .style(btn_qcm_option(p, state))
        .into()
    };

    column![
        row![make_opt(0), make_opt(1)].spacing(14).width(Length::Fill),
        row![make_opt(2), make_opt(3)].spacing(14).width(Length::Fill),
    ]
    .spacing(14)
    .width(Length::Fill)
    .into()
}

fn box_pill<'a>(label: String, box_num: u8, p: Palette) -> Element<'a, Message> {
    container(
        text(label)
            .font(SANS_SEMIBOLD)
            .size(11)
            .shaping(text::Shaping::Advanced),
    )
    .padding([3, 9])
    .style(leitner_box_badge(p, box_num))
    .into()
}
