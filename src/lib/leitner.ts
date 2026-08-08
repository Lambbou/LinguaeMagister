const LEITNER_STORAGE_KEY = 'linguae_magister_leitner_v1';

export interface LeitnerBoxStats {
  box1: number;
  box2: number;
  box3: number;
  box4: number;
  box5: number;
}

export function getLeitnerState(): Record<string, number> {
  if (typeof window === 'undefined') return {};
  try {
    const raw = localStorage.getItem(LEITNER_STORAGE_KEY);
    return raw ? JSON.parse(raw) : {};
  } catch (e) {
    console.error("Error reading Leitner state:", e);
    return {};
  }
}

export function saveLeitnerState(state: Record<string, number>): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(LEITNER_STORAGE_KEY, JSON.stringify(state));
  } catch (e) {
    console.error("Error saving Leitner state:", e);
  }
}

export function getQuestionBox(exerciseId: string): number {
  const state = getLeitnerState();
  return state[exerciseId] || 1;
}

export function updateQuestionBox(exerciseId: string, isCorrect: boolean): number {
  const state = getLeitnerState();
  const currentBox = state[exerciseId] || 1;
  let newBox = currentBox;

  if (isCorrect) {
    newBox = Math.min(currentBox + 1, 5);
  } else {
    newBox = 1; // Reset to Box 1 on error
  }

  state[exerciseId] = newBox;
  saveLeitnerState(state);
  return newBox;
}

/**
  * Selects 10 questions using weighted probability based on Leitner boxes.
  * Lower boxes have higher weights (Box 1: weight 5, Box 2: weight 4, ..., Box 5: weight 1).
  */
export function selectRoundQuestions<T extends { id: string }>(
  allExercises: T[],
  count: number = 10
): T[] {
  if (allExercises.length === 0) return [];
  if (allExercises.length <= count) return [...allExercises];

  const state = getLeitnerState();

  // Create array with weights
  const weightedList: { item: T; weight: number }[] = allExercises.map(item => {
    const box = state[item.id] || 1;
    // Box 1 gets weight 5, Box 5 gets weight 1
    const weight = Math.max(1, 6 - box);
    return { item, weight };
  });

  const selected: T[] = [];
  const pool = [...weightedList];

  while (selected.length < count && pool.length > 0) {
    const totalWeight = pool.reduce((sum, entry) => sum + entry.weight, 0);
    let randomVal = Math.random() * totalWeight;

    for (let i = 0; i < pool.length; i++) {
      randomVal -= pool[i].weight;
      if (randomVal <= 0) {
        selected.push(pool[i].item);
        pool.splice(i, 1); // Remove selected item to avoid duplicates in the same round
        break;
      }
    }
  }

  return selected;
}

export function getBoxStats<T extends { id: string }>(allExercises: T[]): LeitnerBoxStats {
  const state = getLeitnerState();
  const stats: LeitnerBoxStats = { box1: 0, box2: 0, box3: 0, box4: 0, box5: 0 };

  allExercises.forEach(ex => {
    const box = state[ex.id] || 1;
    if (box === 1) stats.box1++;
    else if (box === 2) stats.box2++;
    else if (box === 3) stats.box3++;
    else if (box === 4) stats.box4++;
    else if (box === 5) stats.box5++;
  });

  return stats;
}
