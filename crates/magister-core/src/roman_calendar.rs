//! `roman_calendar` — Moteur philologique et historique des **Fasti Romani**.
//!
//! Modélise l'évolution du calendrier romain depuis le calendrier archaïque à 10 mois de Romulus
//! jusqu'aux réformes de Numa Pompilius, Jules César et Auguste, avec calcul exact :
//! - des *Kalendae*, *Nonae* et *Idus* (décompte inclusif romain, *pridie*, *ante diem*, *bis sextum*),
//! - des accords morphologiques des adjectifs de mois (1re/2e déclinaison vs 3e déclinaison),
//! - des lettres nundinales (`A`..`H`),
//! - et de la correspondance entre années **a.U.c.** (*ab Urbe condita*, ère varronienne `1 a.U.c. = 753 a.Chr.n.`)
//!   et années grégoriennes / juliennes (`a.Chr.n.` / `p.Chr.n.`).

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Date civile grégorienne (`year >= 1`, `month` dans `1..=12`, `day` dans `1..=31`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CivilDate {
    pub year: u32,
    pub month: u8,
    pub day: u8,
}

impl CivilDate {
    pub const fn new(year: u32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Parse une chaîne `YYYY-MM-DD` (utilisée notamment pour les tests et l'aperçu saisonnier).
    pub fn parse_iso(raw: &str) -> Option<Self> {
        let mut parts = raw.trim().split('-');
        let year: u32 = parts.next()?.parse().ok()?;
        let month: u8 = parts.next()?.parse().ok()?;
        let day: u8 = parts.next()?.parse().ok()?;
        if parts.next().is_some() || year == 0 || !(1..=12).contains(&month) || !(1..=31).contains(&day)
        {
            return None;
        }
        Some(Self { year, month, day })
    }
}

/// Convertit un horodatage Unix en secondes (UTC) en [`CivilDate`] (algorithme civil de Howard Hinnant).
pub fn date_from_unix_secs(secs: i64) -> CivilDate {
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)).max(1) as u32;
    CivilDate {
        year,
        month: m as u8,
        day: d as u8,
    }
}

/// Retourne la date locale courante du système (Linux/macOS via `localtime_r`, Windows via `GetLocalTime`,
/// avec repli automatique en UTC sur `SystemTime::now()`).
pub fn current_local_date() -> CivilDate {
    #[cfg(unix)]
    {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as libc::time_t)
            .unwrap_or(0);
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let ptr = unsafe { libc::localtime_r(&now_secs, &mut tm) };
        if !ptr.is_null() {
            let year = (tm.tm_year + 1900).max(1) as u32;
            let month = (tm.tm_mon + 1).clamp(1, 12) as u8;
            let day = tm.tm_mday.clamp(1, 31) as u8;
            return CivilDate { year, month, day };
        }
    }

    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTimeWin {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
        }
        let mut st = SystemTimeWin {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe { GetLocalTime(&mut st) };
        if st.year > 0 && (1..=12).contains(&st.month) && (1..=31).contains(&st.day) {
            return CivilDate {
                year: u32::from(st.year),
                month: st.month as u8,
                day: st.day as u8,
            };
        }
    }

    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    date_from_unix_secs(secs)
}

/// Retourne la date active de l'application : prend en compte la variable optionnelle
/// `LINGUAE_MAGISTER_DATE=YYYY-MM-DD` (pratique pour prévisualiser Noël ou le 1er janvier),
/// sinon la date locale réelle du système [`current_local_date`].
pub fn resolve_today_date() -> CivilDate {
    if let Ok(raw) = std::env::var("LINGUAE_MAGISTER_DATE") {
        if let Some(parsed) = CivilDate::parse_iso(&raw) {
            return parsed;
        }
    }
    current_local_date()
}

/// Décoration et célébration saisonnières de l'interface selon la date du jour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeasonalTheme {
    /// Aucune décoration saisonnière particulière.
    None,
    /// Tout le mois de décembre (hors 25 décembre) : feuilles et baies de houx.
    DecemberHolly,
    /// Le 25 décembre : décoration spéciale de Noël + vœux et récit antique (IVe–VIe siècles).
    ChristmasDay,
    /// Le 1er janvier : décoration spéciale du Nouvel An + vœux et récit antique (Ier siècle).
    NewYearsDay,
}

impl SeasonalTheme {
    /// Détermine le thème saisonnier à partir d'une date civile.
    pub const fn for_date(date: CivilDate) -> Self {
        match (date.month, date.day) {
            (12, 25) => Self::ChristmasDay,
            (12, _) => Self::DecemberHolly,
            (1, 1) => Self::NewYearsDay,
            _ => Self::None,
        }
    }

    /// Indique si la fenêtre doit afficher une décoration saisonnière.
    pub const fn has_window_decoration(self) -> bool {
        !matches!(self, Self::None)
    }

    /// Vœu festif en latin classique pour les jours de fête (25 décembre et 1er janvier).
    pub const fn greeting_latin(self) -> Option<&'static str> {
        match self {
            Self::ChristmasDay => Some("Felix ac Faustus Natalis Domini!"),
            Self::NewYearsDay => Some("Annum Novum Faustum Felicemque Tibi Optamus!"),
            Self::DecemberHolly | Self::None => None,
        }
    }

    /// Sous-titre latin précisant la date romaine et la période historique décrite.
    pub const fn subtitle_latin(self) -> Option<&'static str> {
        match self {
            Self::ChristmasDay => {
                Some("Ante diem octavum Kalendas Ianuarias  •  De Natali Domini saeculis IV–VI p.Chr.n.")
            }
            Self::NewYearsDay => Some("Kalendis Ianuariis  •  De Kalendis Ianuariis saeculo I p.Chr.n."),
            Self::DecemberHolly | Self::None => None,
        }
    }

    /// Court récit en latin classique sur le déroulement de la fête dans l'Antiquité.
    pub const fn historical_essay_latin(self) -> Option<&'static str> {
        match self {
            Self::ChristmasDay => Some(
                "Saeculis quarto, quinto et sexto post Christum natum, dies vicesimus quintus mensis Decembris \
                 (a.d. VIII Kal. Ian.) Romae primum atque inde per totum orbem Romanum sollemniter celebrari coeptus est. \
                 Qua die olim pagani Natalem Solis Invicti brumali tempore colebant, Christiani Christum tamquam verum \
                 « Solem Iustitiae » venerabantur. Per noctem sanctam vigiliae in basilicis — praesertim Romae apud Sanctam \
                 Mariam Maiorem ad Praesepe — cum cereis, psalmis et hymnis Sancti Ambrosii ac Prudentii agebantur; mane autem \
                 fideles Eucharistiam accipiebant, pauperibus eleemosynas et cibos largiebantur, atque inter se pace et laetitia \
                 fraterna convivabantur.",
            ),
            Self::NewYearsDay => Some(
                "Primo saeculo post Christum natum, Kalendae Ianuariae Iano bifronti, deo initiorum ac portarum, sacrae erant. \
                 Summo mane novi consules ordinarii, toga praetexta induti, comitante senatu populoque Romano, in Capitolium \
                 sollemni pompa ascendebant, ubi boves albos Iovi Optimo Maximo immolabant pro salute rei publicae. Cives vero \
                 sibi invicem « bona verba » dicebant, ne quid mali ominis in anno novo accideret, atque « strenas » — ficus, \
                 caryotas, mel et nummos aereos — dabant, ut totus annus dulcis, prosper et felix esset, sicut Ovidius in \
                 Fastorum libro primo cecinit.",
            ),
            Self::DecemberHolly | Self::None => None,
        }
    }
}

/// Les 4 grandes étapes historiques de l'évolution du calendrier romain (pilotées par le curseur 0..=3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalendarEra {
    /// Calendrier archaïque attribué à Romulus : 10 mois (304 jours), de *Martius* à *December*.
    ArchaicRomulean = 0,
    /// Calendrier républicain attribué à Numa Pompilius et aux Décemvirs : 12 mois lunaires-civils (355 jours).
    RepublicanNuma = 1,
    /// Réforme solaire de Jules César (709 a.U.c. / 45 a.Chr.n.) : 12 mois (365/366 jours), *Quintilis* -> *Iulius*.
    JulianCaesar = 2,
    /// Parachèvement d'Auguste (746 a.U.c. / 8 a.Chr.n.) jusqu'à notre époque : *Sextilis* -> *Augustus*.
    AugustanModern = 3,
}

impl CalendarEra {
    pub const ALL: [Self; 4] = [
        Self::ArchaicRomulean,
        Self::RepublicanNuma,
        Self::JulianCaesar,
        Self::AugustanModern,
    ];

    pub fn from_index(idx: u8) -> Self {
        match idx {
            0 => Self::ArchaicRomulean,
            1 => Self::RepublicanNuma,
            2 => Self::JulianCaesar,
            _ => Self::AugustanModern,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    pub fn title_latin(self) -> &'static str {
        match self {
            Self::ArchaicRomulean => "Fasti Romulei (X Menses — CCCIV Dies)",
            Self::RepublicanNuma => "Fasti Pompiliani & Reipublicae (XII Menses — CCCLV Dies)",
            Self::JulianCaesar => "Fasti Iuliani (Reformatio C. Iulii Caesaris — CCCLXV Dies)",
            Self::AugustanModern => "Fasti Augustei & Aetas Nostra ( XII Menses Solares )",
        }
    }

    pub fn period_label_latin(self) -> &'static str {
        match self {
            Self::ArchaicRomulean => "I – XL a.U.c.  •  753 – 714 a.Chr.n.",
            Self::RepublicanNuma => "XLI – DCCVIII a.U.c.  •  713 – 46 a.Chr.n.",
            Self::JulianCaesar => "DCCIX – DCCXLV a.U.c.  •  45 – 9 a.Chr.n.",
            Self::AugustanModern => "DCCXLVI – MMDCCLXXIX+ a.U.c.  •  8 a.Chr.n. – Hodie",
        }
    }

    /// Année a.U.c. emblématique proposée par défaut lorsqu'on bascule vers cette époque.
    pub fn default_auc_year(self) -> u32 {
        match self {
            Self::ArchaicRomulean => 1,   // 753 a.Chr.n. : Fondation de Rome
            Self::RepublicanNuma => 691,  // 63 a.Chr.n. : Consulat de Cicéron
            Self::JulianCaesar => 710,    // 44 a.Chr.n. : An II julien, Quintilis -> Iulius
            Self::AugustanModern => civil_to_auc_year(resolve_today_date().year, true),
        }
    }

    /// Note historique synthétique décrivant les caractéristiques de cette époque.
    pub fn historical_summary(self) -> &'static str {
        match self {
            Self::ArchaicRomulean => {
                "Calendrier archaïque de 10 mois (304 jours) s'ouvrant aux Kalendes de Mars. \
                 Quatre mois « pleins » de 31 jours (Martius, Maius, Quintilis, October : Nones le 7, Ides le 15) \
                 alternent avec six mois « creux » de 30 jours (Nones le 5, Ides le 13), suivis d'environ 61 jours d'hiver hors-mois."
            }
            Self::RepublicanNuma => {
                "Calendrier pré-julien de 12 mois (355 jours) attribué à Numa Pompilius. \
                 Ajout de Ianuarius (29 j.) et Februarius (28 j., seul mois pair, dédié aux purifications). \
                 Par crainte religieuse des nombres pairs, les anciens mois de 30 jours passent à 29 jours."
            }
            Self::JulianCaesar => {
                "Réforme solaire de Jules César et Sosigène d'Alexandrie (45 av. J.-C. / 709 a.U.c.) : \
                 l'année passe à 365 jours (+1 jour bissextile tous les 4 ans par doublement du 6e jour avant les Kalendes de Mars). \
                 Quintilis devient Iulius (44 av. J.-C.), tandis que le 8e mois se nomme encore Sextilis."
            }
            Self::AugustanModern => {
                "En 8 av. J.-C. (746 a.U.c.), le Sénat renomme Sextilis en Augustus et parachève l'application des années bissextiles. \
                 Les Nones restent fixées au 7 et les Ides au 15 pour Mars, Mai, Juillet et Octobre (règle MILMO), \
                 et aux 5 et 13 pour tous les autres mois."
            }
        }
    }
}

/// Classe flexionnelle de l'adjectif de mois latin (féminin pluriel pour s'accorder avec *Kalendae, Nonae, Idus*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthDeclension {
    /// 1re classe (`-us, -a, -um`) : acc. f. pl. `-as`, abl. f. pl. `-is` (*Martias / Martiis*, *Ianuarias / Ianuariis*...).
    FirstSecond,
    /// 2e classe (3e déclinaison `-is` / `-ber, -bris`) : acc. f. pl. `-es`, abl. f. pl. `-ibus` (*Apriles / Aprilibus*, *Decembres / Decembribus*...).
    Third,
}

/// Définition philologique et calendaire d'un mois romain dans une époque donnée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomanMonthSpec {
    pub index_in_year: usize,
    pub name_nominative: &'static str,
    pub stem: &'static str,
    pub abbrev: &'static str,
    pub declension: MonthDeclension,
    pub days: u8,
    pub nonae_day: u8,
    pub idus_day: u8,
}

impl RomanMonthSpec {
    /// Forme à l'accusatif féminin pluriel (après *ante diem ...* ou *pridie*).
    pub fn accusative_fem_pl(&self) -> String {
        match self.declension {
            MonthDeclension::FirstSecond => format!("{}as", self.stem),
            MonthDeclension::Third => format!("{}es", self.stem),
        }
    }

    /// Forme à l'ablatif féminin pluriel (aux jours cardinaux *Kalendis*, *Nonis*, *Idibus*).
    pub fn ablative_fem_pl(&self) -> String {
        match self.declension {
            MonthDeclension::FirstSecond => format!("{}is", self.stem),
            MonthDeclension::Third => format!("{}ibus", self.stem),
        }
    }
}

/// Convertit un entier `1..=4999` en chiffres romains classiques.
pub fn to_roman_numeral(mut n: u32) -> String {
    if n == 0 {
        return "N".to_string();
    }
    n = n.min(4999);
    let table = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (val, sym) in table {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    out
}

/// Convertit une année *ab Urbe condita* (`auc >= 1`) en année civile avant/après J.-C.
/// Ère varronienne : `1 a.U.c. = 753 a.Chr.n.`, `753 a.U.c. = 1 a.Chr.n.`, `754 a.U.c. = 1 p.Chr.n.`.
/// Retourne `(valeur_absolue, est_apres_jc)`.
pub fn auc_to_civil_year(auc: u32) -> (u32, bool) {
    let clamped = auc.max(1);
    if clamped <= 753 {
        (754 - clamped, false)
    } else {
        (clamped - 753, true)
    }
}

/// Convertit une année civile (`year >= 1`, `is_ad = true` pour `p.Chr.n.`, `false` pour `a.Chr.n.`) en année `a.U.c.`.
pub fn civil_to_auc_year(year: u32, is_ad: bool) -> u32 {
    let y = year.max(1);
    if is_ad {
        753 + y
    } else {
        754_u32.saturating_sub(y).max(1)
    }
}

/// Formate l'équivalent grégorien/julien en latin académique (`"44 a.Chr.n."` ou `"2026 p.Chr.n."`).
pub fn format_civil_year_latin(auc: u32) -> String {
    let (yr, is_ad) = auc_to_civil_year(auc);
    if is_ad {
        format!("{yr} p.Chr.n.")
    } else {
        format!("{yr} a.Chr.n.")
    }
}

/// Indique si une année `a.U.c.` comporte un jour bissextile en février (uniquement pour les ères julienne et augustéenne).
pub fn is_leap_year(era: CalendarEra, auc: u32) -> bool {
    match era {
        CalendarEra::ArchaicRomulean | CalendarEra::RepublicanNuma => false,
        CalendarEra::JulianCaesar | CalendarEra::AugustanModern => {
            let (civil_yr, is_ad) = auc_to_civil_year(auc);
            if is_ad && civil_yr >= 1582 {
                (civil_yr % 4 == 0 && civil_yr % 100 != 0) || civil_yr % 400 == 0
            } else {
                // En chronologie astronomique sans an 0 : 1 a.Chr.n. (753 AUC) = an 0, 45 a.Chr.n. (709 AUC) = an -44
                (auc as i64 - 753) % 4 == 0
            }
        }
    }
}

/// Retourne la liste ordonnée des mois pour une époque et une année `a.U.c.` données.
pub fn months_for_era(era: CalendarEra, auc_year: u32) -> Vec<RomanMonthSpec> {
    let feb_days = if is_leap_year(era, auc_year) { 29 } else { 28 };

    match era {
        CalendarEra::ArchaicRomulean => vec![
            m(0, "Martius", "Marti", "Mart.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(1, "Aprilis", "April", "Apr.", MonthDeclension::Third, 30, 5, 13),
            m(2, "Maius", "Mai", "Mai.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(3, "Iunius", "Iuni", "Iun.", MonthDeclension::FirstSecond, 30, 5, 13),
            m(4, "Quintilis", "Quintil", "Quint.", MonthDeclension::Third, 31, 7, 15),
            m(5, "Sextilis", "Sextil", "Sext.", MonthDeclension::Third, 30, 5, 13),
            m(6, "September", "Septembr", "Sept.", MonthDeclension::Third, 30, 5, 13),
            m(7, "October", "Octobr", "Oct.", MonthDeclension::Third, 31, 7, 15),
            m(8, "November", "Novembr", "Nov.", MonthDeclension::Third, 30, 5, 13),
            m(9, "December", "Decembr", "Dec.", MonthDeclension::Third, 30, 5, 13),
        ],
        CalendarEra::RepublicanNuma => vec![
            m(0, "Ianuarius", "Ianuari", "Ian.", MonthDeclension::FirstSecond, 29, 5, 13),
            m(1, "Februarius", "Februari", "Feb.", MonthDeclension::FirstSecond, 28, 5, 13),
            m(2, "Martius", "Marti", "Mart.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(3, "Aprilis", "April", "Apr.", MonthDeclension::Third, 29, 5, 13),
            m(4, "Maius", "Mai", "Mai.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(5, "Iunius", "Iuni", "Iun.", MonthDeclension::FirstSecond, 29, 5, 13),
            m(6, "Quintilis", "Quintil", "Quint.", MonthDeclension::Third, 31, 7, 15),
            m(7, "Sextilis", "Sextil", "Sext.", MonthDeclension::Third, 29, 5, 13),
            m(8, "September", "Septembr", "Sept.", MonthDeclension::Third, 29, 5, 13),
            m(9, "October", "Octobr", "Oct.", MonthDeclension::Third, 31, 7, 15),
            m(10, "November", "Novembr", "Nov.", MonthDeclension::Third, 29, 5, 13),
            m(11, "December", "Decembr", "Dec.", MonthDeclension::Third, 29, 5, 13),
        ],
        CalendarEra::JulianCaesar => vec![
            m(0, "Ianuarius", "Ianuari", "Ian.", MonthDeclension::FirstSecond, 31, 5, 13),
            m(1, "Februarius", "Februari", "Feb.", MonthDeclension::FirstSecond, feb_days, 5, 13),
            m(2, "Martius", "Marti", "Mart.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(3, "Aprilis", "April", "Apr.", MonthDeclension::Third, 30, 5, 13),
            m(4, "Maius", "Mai", "Mai.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(5, "Iunius", "Iuni", "Iun.", MonthDeclension::FirstSecond, 30, 5, 13),
            m(6, "Iulius", "Iuli", "Iul.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(7, "Sextilis", "Sextil", "Sext.", MonthDeclension::Third, 31, 5, 13),
            m(8, "September", "Septembr", "Sept.", MonthDeclension::Third, 30, 5, 13),
            m(9, "October", "Octobr", "Oct.", MonthDeclension::Third, 31, 7, 15),
            m(10, "November", "Novembr", "Nov.", MonthDeclension::Third, 30, 5, 13),
            m(11, "December", "Decembr", "Dec.", MonthDeclension::Third, 31, 5, 13),
        ],
        CalendarEra::AugustanModern => vec![
            m(0, "Ianuarius", "Ianuari", "Ian.", MonthDeclension::FirstSecond, 31, 5, 13),
            m(1, "Februarius", "Februari", "Feb.", MonthDeclension::FirstSecond, feb_days, 5, 13),
            m(2, "Martius", "Marti", "Mart.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(3, "Aprilis", "April", "Apr.", MonthDeclension::Third, 30, 5, 13),
            m(4, "Maius", "Mai", "Mai.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(5, "Iunius", "Iuni", "Iun.", MonthDeclension::FirstSecond, 30, 5, 13),
            m(6, "Iulius", "Iuli", "Iul.", MonthDeclension::FirstSecond, 31, 7, 15),
            m(7, "Augustus", "August", "Aug.", MonthDeclension::FirstSecond, 31, 5, 13),
            m(8, "September", "Septembr", "Sept.", MonthDeclension::Third, 30, 5, 13),
            m(9, "October", "Octobr", "Oct.", MonthDeclension::Third, 31, 7, 15),
            m(10, "November", "Novembr", "Nov.", MonthDeclension::Third, 30, 5, 13),
            m(11, "December", "Decembr", "Dec.", MonthDeclension::Third, 31, 5, 13),
        ],
    }
}

#[allow(clippy::too_many_arguments)]
fn m(
    index_in_year: usize,
    name_nominative: &'static str,
    stem: &'static str,
    abbrev: &'static str,
    declension: MonthDeclension,
    days: u8,
    nonae_day: u8,
    idus_day: u8,
) -> RomanMonthSpec {
    RomanMonthSpec {
        index_in_year,
        name_nominative,
        stem,
        abbrev,
        declension,
        days,
        nonae_day,
        idus_day,
    }
}

/// Adjectif numéral ordinal latin à l'accusatif masculin singulier (`ante diem <ordinal> ...`).
pub fn latin_ordinal_acc_masc(n: u8) -> &'static str {
    match n {
        3 => "tertium",
        4 => "quartum",
        5 => "quintum",
        6 => "sextum",
        7 => "septimum",
        8 => "octavum",
        9 => "nonum",
        10 => "decimum",
        11 => "undecimum",
        12 => "duodecimum",
        13 => "tertium decimum",
        14 => "quartum decimum",
        15 => "quintum decimum",
        16 => "sextum decimum",
        17 => "septimum decimum",
        18 => "duodevicesimum",
        19 => "undevicesimum",
        _ => "vicesimum",
    }
}

/// Nature d'un jour dans la division tripartite du mois romain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomanDayKind {
    Kalendae,
    AnteDiemNonas(u8),
    PridieNonas,
    Nonae,
    AnteDiemIdus(u8),
    PridieIdus,
    Idus,
    BisSextumKalendas,
    AnteDiemKalendas(u8),
    PridieKalendas,
}

impl RomanDayKind {
    /// Vrai s'il s'agit d'un des 3 jours pivots du mois (*Kalendae*, *Nonae*, *Idus*).
    pub fn is_dividing_day(self) -> bool {
        matches!(self, Self::Kalendae | Self::Nonae | Self::Idus)
    }
}

/// Informations complètes d'une journée romaine pour l'affichage dans la grille,
/// la grande phrase centrale et le panneau d'explication philologique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomanDayDetails {
    pub day_of_month: u8,
    pub nundinal_letter: char,
    pub kind: RomanDayKind,
    /// Étiquette compacte affichée dans la case du calendrier (ex. `"a.d. IV Kal. Dec."`).
    pub short_cell_label: String,
    /// Formule latine complète du jour (ex. `"ante diem quartum Kalendas Decembres"` ou `"Idibus Martiis"`).
    pub latin_date_formula: String,
    /// Abréviation épigraphique classique avec l'année (ex. `"a.d. IV Kal. Dec. • MMDCCLXXIX a.U.c."`).
    pub epigraphic_citation: String,
    /// Grande phrase latine complète affichée centrée en haut de la vue.
    pub hero_sentence_latin: String,
    /// Explication détaillée du calcul inclusif, de la grammaire et des fêtes éventuelles.
    pub pedagogical_explanation: String,
    /// Fête ou événement historique romain notable ce jour-là, le cas échéant.
    pub notable_festival: Option<&'static str>,
}

/// Génère le tableau complet de tous les jours d'un mois donné.
pub fn build_month_days(
    era: CalendarEra,
    auc_year: u32,
    month_index: usize,
) -> Vec<RomanDayDetails> {
    let months = months_for_era(era, auc_year);
    if months.is_empty() {
        return Vec::new();
    }
    let idx = month_index.min(months.len() - 1);
    let current_month = &months[idx];
    let next_month = &months[(idx + 1) % months.len()];

    // Calcul du rang du 1er jour du mois dans l'année pour la lettre nundinale continue (A..H)
    let days_before_month: usize = months[..idx].iter().map(|m| usize::from(m.days)).sum();
    let leap_feb = matches!(era, CalendarEra::JulianCaesar | CalendarEra::AugustanModern)
        && current_month.name_nominative == "Februarius"
        && current_month.days == 29;

    let mut result = Vec::with_capacity(usize::from(current_month.days));
    for d in 1..=current_month.days {
        let day_of_year_zero_based = days_before_month + usize::from(d - 1);
        let nundinal_letter = (b'A' + (day_of_year_zero_based % 8) as u8) as char;
        result.push(compute_single_day(
            era,
            auc_year,
            current_month,
            next_month,
            d,
            nundinal_letter,
            leap_feb,
        ));
    }
    result
}

fn compute_single_day(
    era: CalendarEra,
    auc_year: u32,
    month: &RomanMonthSpec,
    next_month: &RomanMonthSpec,
    d: u8,
    nundinal_letter: char,
    leap_feb: bool,
) -> RomanDayDetails {
    let auc_roman = to_roman_numeral(auc_year);
    let civil_str = format_civil_year_latin(auc_year);
    let acc_curr = month.accusative_fem_pl();
    let abl_curr = month.ablative_fem_pl();
    let acc_next = next_month.accusative_fem_pl();

    let (kind, short_cell_label, latin_date_formula, abbrev_date, calc_explanation) = if d == 1 {
        let formula = format!("Kalendis {abl_curr}");
        let abbrev = format!("Kal. {}", month.abbrev);
        let expl = format!(
            "1er jour du mois ({name}) : les **Kalendae** (du verbe archaïque *calāre*, « proclamer »), \
             jour de la nouvelle lune où le pontife proclamait au peuple le nombre de jours jusqu'aux Nones. \
             Employé seul à l'ablatif pluriel de temps : *{formula}*.",
            name = month.name_nominative
        );
        (
            RomanDayKind::Kalendae,
            format!("Kal. {}", month.abbrev),
            formula,
            abbrev,
            expl,
        )
    } else if d < month.nonae_day {
        if d == month.nonae_day - 1 {
            let formula = format!("pridie Nonas {acc_curr}");
            let abbrev = format!("Prid. Non. {}", month.abbrev);
            let expl = format!(
                "Veille des Nones de {name} (fixées le {nonae}). En latin, la veille d'un jour pivot \
                 s'exprime toujours par **pridie** suivi de l'accusatif pluriel : *{formula}*.",
                name = month.name_nominative,
                nonae = month.nonae_day
            );
            (
                RomanDayKind::PridieNonas,
                "Prid. Non.".to_string(),
                formula,
                abbrev,
                expl,
            )
        } else {
            let count = month.nonae_day - d + 1;
            let rom_c = to_roman_numeral(u32::from(count));
            let ord = latin_ordinal_acc_masc(count).trim();
            let formula = format!("ante diem {ord} Nonas {acc_curr}");
            let abbrev = format!("a.d. {rom_c} Non. {}", month.abbrev);
            let expl = format!(
                "**Décompte inclusif vers les Nones** (le {nonae} de {name}) : les Romains comptent à la fois \
                 le jour de départ ({d}) et le jour d'arrivée ({nonae}), soit `{nonae} - {d} + 1 = {count}` -> \
                 *{formula}* (`{abbrev}`). Par attraction syntaxique, toute la locution est à l'accusatif.",
                nonae = month.nonae_day,
                name = month.name_nominative
            );
            (
                RomanDayKind::AnteDiemNonas(count),
                format!("a.d. {rom_c} Non."),
                formula,
                abbrev,
                expl,
            )
        }
    } else if d == month.nonae_day {
        let formula = format!("Nonis {abl_curr}");
        let abbrev = format!("Non. {}", month.abbrev);
        let expl = format!(
            "Jour des **Nonae** de {name} (le {nonae}) : ainsi nommées parce qu'elles tombent toujours \
             le **9e jour** (*nonus dies* en compte inclusif : `{idus} - {nonae} + 1 = 9`) avant les Ides ({idus}). \
             Exprimé à l'ablatif pluriel : *{formula}*.",
            name = month.name_nominative,
            nonae = month.nonae_day,
            idus = month.idus_day
        );
        (
            RomanDayKind::Nonae,
            "Nonae".to_string(),
            formula,
            abbrev,
            expl,
        )
    } else if d < month.idus_day {
        if d == month.idus_day - 1 {
            let formula = format!("pridie Idus {acc_curr}");
            let abbrev = format!("Prid. Id. {}", month.abbrev);
            let expl = format!(
                "Veille des Ides de {name} (fixées le {idus}) : exprimée par **pridie** + accusatif féminin pluriel (*{formula}*).",
                name = month.name_nominative,
                idus = month.idus_day
            );
            (
                RomanDayKind::PridieIdus,
                "Prid. Id.".to_string(),
                formula,
                abbrev,
                expl,
            )
        } else {
            let count = month.idus_day - d + 1;
            let rom_c = to_roman_numeral(u32::from(count));
            let ord = latin_ordinal_acc_masc(count).trim();
            let formula = format!("ante diem {ord} Idus {acc_curr}");
            let abbrev = format!("a.d. {rom_c} Id. {}", month.abbrev);
            let expl = format!(
                "**Décompte inclusif vers les Ides** (le {idus} de {name}) : en comptant le jour présent ({d}) \
                 et le jour des Ides ({idus}), on obtient `{idus} - {d} + 1 = {count}` -> *{formula}* (`{abbrev}`).",
                idus = month.idus_day,
                name = month.name_nominative
            );
            (
                RomanDayKind::AnteDiemIdus(count),
                format!("a.d. {rom_c} Id."),
                formula,
                abbrev,
                expl,
            )
        }
    } else if d == month.idus_day {
        let formula = format!("Idibus {abl_curr}");
        let abbrev = format!("Id. {}", month.abbrev);
        let expl = format!(
            "Jour des **Idus** de {name} (le {idus}) : milieu originel du mois lunaire (pleine lune, \
             du verbe étrusque *iduāre*, « diviser »), consacré à Jupiter. Exprimé à l'ablatif pluriel : *{formula}*.",
            name = month.name_nominative,
            idus = month.idus_day
        );
        (
            RomanDayKind::Idus,
            "Idus".to_string(),
            formula,
            abbrev,
            expl,
        )
    } else {
        // Après les Ides : décompte vers les Kalendes du mois SUIVANT
        let winter_note = if era == CalendarEra::ArchaicRomulean && month.name_nominative == "December" {
            " *(Note : dans le calendrier archaïque à 10 mois de Romulus, la fin de décembre ouvrait sur une période hivernale sans mois d'environ 61 jours avant le retour des Kalendes de Mars.)*"
        } else {
            ""
        };

        if d == month.days {
            let formula = format!("pridie Kalendas {acc_next}");
            let abbrev = format!("Prid. Kal. {}", next_month.abbrev);
            let expl = format!(
                "Dernier jour de {curr} ({days} jours dans cette époque), donc **veille des Kalendes de {next}** : *{formula}*.{winter_note}",
                curr = month.name_nominative,
                days = month.days,
                next = next_month.name_nominative
            );
            (
                RomanDayKind::PridieKalendas,
                format!("Prid. Kal. {}", next_month.abbrev),
                formula,
                abbrev,
                expl,
            )
        } else if leap_feb && d == 24 {
            // Authentique jour bissextile romain : 24 février !
            let formula = format!("ante diem bis sextum Kalendas {acc_next}");
            let abbrev = format!("a.d. bis VI Kal. {}", next_month.abbrev);
            let expl = format!(
                "**Jour bissextile (*dies bis sextus*) !** Lors d'une année julienne bissextile (29 jours en février), \
                 les Romains n'ajoutaient pas un « 29 février » à la fin, mais doublaient le 6e jour avant les Kalendes de Mars (le 24 février) : \
                 *{formula}* — d'où provient notre adjectif français **« bissextile »** !"
            );
            (
                RomanDayKind::BisSextumKalendas,
                format!("a.d. bis VI Kal. {}", next_month.abbrev),
                formula,
                abbrev,
                expl,
            )
        } else {
            // Pour février bissextile (29 j.) : les jours 14..23 gardent le compte d'un mois de 28 jours (XVI..VII),
            // le 24 est `bis VI`, et les jours 25..28 reprennent `VI..III` (`29 - d + 2` pour 25..28 donne 6..3 !
            // tandis que pour 14..23, `28 - d + 2` donne 16..7 !).
            let effective_month_len = if leap_feb && d < 24 { 28 } else { month.days };
            let count = effective_month_len - d + 2;
            let rom_c = to_roman_numeral(u32::from(count));
            let ord = latin_ordinal_acc_masc(count).trim();
            let formula = format!("ante diem {ord} Kalendas {acc_next}");
            let abbrev = format!("a.d. {rom_c} Kal. {}", next_month.abbrev);
            let expl = format!(
                "**Décompte inclusif vers les Kalendes du mois suivant ({next})** : {curr} compte ici **{days} jours**. \
                 On additionne les jours restants dans {curr} (`{eff} - {d} + 1`) + 1 pour le jour des Kalendes de {next}, \
                 soit `{eff} - {d} + 2 = {count}` -> *{formula}* (`{abbrev}`).{winter_note}",
                next = next_month.name_nominative,
                curr = month.name_nominative,
                days = month.days,
                eff = effective_month_len
            );
            (
                RomanDayKind::AnteDiemKalendas(count),
                format!("a.d. {rom_c} Kal. {}", next_month.abbrev),
                formula,
                abbrev,
                expl,
            )
        }
    };

    let festival = lookup_notable_festival(month.name_nominative, d);
    let mut full_explanation = calc_explanation;
    if let Some(fest) = festival {
        full_explanation.push_str("\n\n🏛️ Mémoire romaine : ");
        full_explanation.push_str(fest);
    }

    let hero_sentence_latin = format!(
        "Dies est {latin_date_formula}, anno {auc_roman} ab Urbe condita ({civil_str})."
    );
    let epigraphic_citation = format!("{abbrev_date}  •  {auc_roman} a.U.c. ({civil_str})");

    RomanDayDetails {
        day_of_month: d,
        nundinal_letter,
        kind,
        short_cell_label,
        latin_date_formula,
        epigraphic_citation,
        hero_sentence_latin,
        pedagogical_explanation: full_explanation,
        notable_festival: festival,
    }
}

fn lookup_notable_festival(month_name: &str, day: u8) -> Option<&'static str> {
    match (month_name, day) {
        ("Ianuarius", 1) => Some("Kalendae Ianuariae : entrée en charge des consuls depuis 601 a.U.c. (153 av. J.-C.), vœux solennels à Janus."),
        ("Ianuarius", 9) => Some("Agonalia : fête archaïque dédiée à Janus par le Rex Sacrorum."),
        ("Februarius", 15) => Some("Lupercalia : très ancienne fête de purification et de fécondité célébrée autour du Palatin."),
        ("Februarius", 23) => Some("Terminalia : fête du dieu Terminus, ancienne clôture sacrée de l'année romaine."),
        ("Martius", 1) => Some("Kalendae Martiae : Nouvel An originel de Rome, renouvellement du feu sacré de Vesta et procession des Saliens."),
        ("Martius", 15) => Some("Idus Martiae : fête d'Anna Perenna ; date de l'assassinat de Jules César en 710 a.U.c. (44 av. J.-C.)."),
        ("Martius", 17) => Some("Liberalia : prise de la toge virile (*toga virilis*) par les jeunes citoyens romains."),
        ("Aprilis", 21) => Some("Parilia (Natalis Urbis) : anniversaire traditionnel de la fondation de Rome par Romulus (I a.U.c. / 753 av. J.-C.)."),
        ("Maius", 9) => Some("Lemuria : rites nocturnes domestiques destinés à apaiser les esprits des défunts."),
        ("Iunius", 9) => Some("Vestalia : fête majeure de Vesta, gardienne du foyer civique de Rome."),
        ("Quintilis" | "Iulius", 12) => Some("Dies natalis C. Iulii Caesaris (né en 654 a.U.c. / 100 av. J.-C.), raison du renommage de Quintilis en Iulius."),
        ("Sextilis" | "Augustus", 23) => Some("Volcanalia : feux propitiatoires dédiés à Vulcain pour protéger les greniers à blé."),
        ("September", 5..=19) if day == 13 => Some("Idus Septembres : banquet sacré de Jupiter (*Epulum Iovis*) au cœur des Ludi Romani."),
        ("October", 15) => Some("Idus Octobres : rite archaïque de l'Equus October au Champ de Mars."),
        ("December", 17) => Some("Saturnalia : grande fête populaire de Saturne (banquets, échange de présents et liberté festive)."),
        ("December", 25) => Some("Dies Natalis Solis Invicti (époque impériale tardive) : célébration du solstice d'hiver."),
        _ => None,
    }
}
