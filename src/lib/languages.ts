export interface Language {
  code: string;
  nameLatin: string;
  nameFrench: string;
  nameNative: string;
  flagEmoji: string;
  hasDeclensions: boolean;
  hasConjugations: boolean;
  isSourceLanguage: boolean;
  isTargetLanguage: boolean;
}

export const LANGUAGES: Language[] = [
  {
    code: 'lat',
    nameLatin: 'Lingua Latina',
    nameFrench: 'Latin',
    nameNative: 'Lingua Latina',
    flagEmoji: '🏛️',
    hasDeclensions: true,
    hasConjugations: true,
    isSourceLanguage: true,
    isTargetLanguage: true
  },
  {
    code: 'grc',
    nameLatin: 'Lingua Graeca Antiqua',
    nameFrench: 'Grec ancien',
    nameNative: 'Ἑλληνικὴ γλῶσσα',
    flagEmoji: '📜',
    hasDeclensions: true,
    hasConjugations: true,
    isSourceLanguage: true,
    isTargetLanguage: true
  },
  {
    code: 'deu',
    nameLatin: 'Lingua Germanica',
    nameFrench: 'Allemand',
    nameNative: 'Deutsch',
    flagEmoji: '🇩🇪',
    hasDeclensions: true,
    hasConjugations: true,
    isSourceLanguage: true,
    isTargetLanguage: true
  },
  {
    code: 'ita',
    nameLatin: 'Lingua Italica',
    nameFrench: 'Italien',
    nameNative: 'Italiano',
    flagEmoji: '🇮🇹',
    hasDeclensions: false,
    hasConjugations: true,
    isSourceLanguage: true,
    isTargetLanguage: true
  },
  {
    code: 'ell',
    nameLatin: 'Lingua Graeca Moderna',
    nameFrench: 'Grec moderne',
    nameNative: 'Ελληνικά',
    flagEmoji: '🇬🇷',
    hasDeclensions: true,
    hasConjugations: true,
    isSourceLanguage: true,
    isTargetLanguage: true
  },
  {
    code: 'fra',
    nameLatin: 'Lingua Gallica',
    nameFrench: 'Français',
    nameNative: 'Français',
    flagEmoji: '🇫🇷',
    hasDeclensions: false,
    hasConjugations: false,
    isSourceLanguage: false,
    isTargetLanguage: true
  },
  {
    code: 'eng',
    nameLatin: 'Lingua Angelica',
    nameFrench: 'Anglais',
    nameNative: 'English',
    flagEmoji: '🇬🇧',
    hasDeclensions: false,
    hasConjugations: false,
    isSourceLanguage: false,
    isTargetLanguage: true
  }
];

export function getLanguageByCode(code: string): Language | undefined {
  if (!code) return undefined;
  const lower = code.toLowerCase();
  return LANGUAGES.find(l => 
    l.code.toLowerCase() === lower ||
    l.nameFrench.toLowerCase() === lower ||
    l.nameLatin.toLowerCase() === lower ||
    l.nameNative.toLowerCase() === lower
  );
}

export function getLanguageLabel(code: string): string {
  const lang = getLanguageByCode(code);
  return lang ? `${lang.flagEmoji} ${lang.nameLatin}` : (code || 'Inconnu');
}

export function getSourceLanguages(): Language[] {
  return LANGUAGES.filter(l => l.isSourceLanguage);
}

export function getTargetLanguages(): Language[] {
  return LANGUAGES.filter(l => l.isTargetLanguage);
}

export function getDeclensionLanguages(): Language[] {
  return LANGUAGES.filter(l => l.hasDeclensions);
}

export function getConjugationLanguages(): Language[] {
  return LANGUAGES.filter(l => l.hasConjugations);
}
