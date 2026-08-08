import { LATIN_CONJUGATIONS } from './data/conjugations/latin';
import { GREEK_CONJUGATIONS } from './data/conjugations/greek';
import { GERMAN_CONJUGATIONS } from './data/conjugations/german';
import { ITALIAN_CONJUGATIONS } from './data/conjugations/italian';
import { MODERN_GREEK_CONJUGATIONS } from './data/conjugations/modernGreek';

export interface ConjugationExercise {
  id: string;
  languageCode: string; // 'lat', 'grc', 'deu', 'ita', 'ell'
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

export const CONJUGATION_EXERCISES: ConjugationExercise[] = [
  ...LATIN_CONJUGATIONS,
  ...GREEK_CONJUGATIONS,
  ...GERMAN_CONJUGATIONS,
  ...ITALIAN_CONJUGATIONS,
  ...MODERN_GREEK_CONJUGATIONS
];

export function getExercisesForConjugation(languageCode?: string, difficulty?: string): ConjugationExercise[] {
  return CONJUGATION_EXERCISES.filter(ex => {
    if (languageCode && ex.languageCode !== languageCode) return false;
    if (difficulty && ex.difficulty !== difficulty) return false;
    return true;
  });
}
