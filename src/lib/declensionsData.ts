import { LATIN_DECLENSIONS } from './data/declensions/latin';
import { GREEK_DECLENSIONS } from './data/declensions/greek';
import { GERMAN_DECLENSIONS } from './data/declensions/german';
import { MODERN_GREEK_DECLENSIONS } from './data/declensions/modernGreek';

export interface DeclensionExercise {
  id: string;
  languageCode: string; // 'lat', 'grc', 'deu', 'ell'
  title: string;
  category: string;
  difficulty: 'beginner' | 'intermediate' | 'advanced';
  sentence: string;
  sentenceTranslation: string;
  targetLemma: string;
  grammaticalTarget: string;
  options: string[];
  correctIndex: number;
  explanation: string;
}

export const DECLENSION_EXERCISES: DeclensionExercise[] = [
  ...LATIN_DECLENSIONS,
  ...GREEK_DECLENSIONS,
  ...GERMAN_DECLENSIONS,
  ...MODERN_GREEK_DECLENSIONS
];

export function getExercisesForDeclension(languageCode?: string, difficulty?: string): DeclensionExercise[] {
  return DECLENSION_EXERCISES.filter(ex => {
    if (languageCode && ex.languageCode !== languageCode) return false;
    if (difficulty && ex.difficulty !== difficulty) return false;
    return true;
  });
}
