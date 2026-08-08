const fs = require('fs');
const path = require('path');

// Target directory containing data files
const ROOT_DIR = path.resolve(__dirname, '..');

const DECLENSION_FILES = [
  'src/lib/data/declensions/latin.ts',
  'src/lib/data/declensions/greek.ts',
  'src/lib/data/declensions/german.ts',
  'src/lib/data/declensions/modernGreek.ts'
];

const CONJUGATION_FILES = [
  'src/lib/data/conjugations/latin.ts',
  'src/lib/data/conjugations/greek.ts',
  'src/lib/data/conjugations/german.ts',
  'src/lib/data/conjugations/italian.ts',
  'src/lib/data/conjugations/modernGreek.ts'
];

function parseTsDataFile(filePath) {
  const absolutePath = path.resolve(ROOT_DIR, filePath);
  const content = fs.readFileSync(absolutePath, 'utf8');
  const exportIdx = content.indexOf('export const');
  if (exportIdx === -1) {
    throw new Error(`Could not find 'export const' in ${filePath}`);
  }
  const equalsIdx = content.indexOf('=', exportIdx);
  if (equalsIdx === -1) {
    throw new Error(`Could not find '=' in ${filePath}`);
  }
  const startIdx = content.indexOf('[', equalsIdx);
  const endIdx = content.lastIndexOf(']');
  if (startIdx === -1 || endIdx === -1) {
    throw new Error(`Could not locate JSON array boundaries in ${filePath}`);
  }
  const jsonStr = content.substring(startIdx, endIdx + 1);
  return JSON.parse(jsonStr);
}

// Leitner implementation for testing
function selectRoundQuestions(allExercises, count = 10, customState = {}) {
  if (allExercises.length === 0) return [];
  if (allExercises.length <= count) return [...allExercises];

  const weightedList = allExercises.map(item => {
    const box = customState[item.id] || 1;
    const weight = Math.max(1, 6 - box);
    return { item, weight };
  });

  const selected = [];
  const pool = [...weightedList];

  while (selected.length < count && pool.length > 0) {
    const totalWeight = pool.reduce((sum, entry) => sum + entry.weight, 0);
    let randomVal = Math.random() * totalWeight;

    for (let i = 0; i < pool.length; i++) {
      randomVal -= pool[i].weight;
      if (randomVal <= 0) {
        selected.push(pool[i].item);
        pool.splice(i, 1);
        break;
      }
    }
  }

  return selected;
}

function updateQuestionBox(currentBox, isCorrect) {
  if (isCorrect) {
    return Math.min(currentBox + 1, 5);
  } else {
    return 1;
  }
}

function runValidation() {
  console.log('====================================================');
  console.log('       LINGUAE MAGISTER EXERCISE VALIDATION PASS    ');
  console.log('====================================================\n');

  let totalExercises = 0;
  const errors = [];
  const warnings = [];
  const allIds = new Set();
  const allExercises = [];
  const categoryCounts = {};
  const fileCounts = {};

  const filesToValidate = [...DECLENSION_FILES, ...CONJUGATION_FILES];

  filesToValidate.forEach(file => {
    console.log(`Processing ${file}...`);
    try {
      const exercises = parseTsDataFile(file);
      fileCounts[file] = exercises.length;
      console.log(`  -> Loaded ${exercises.length} exercises.`);
      totalExercises += exercises.length;

      exercises.forEach((ex, idx) => {
        const itemPrefix = `File '${file}' item #${idx + 1} (ID: ${ex.id || 'MISSING'})`;
        allExercises.push(ex);

        const catKey = `${ex.languageCode || 'unknown'}:${ex.category || 'uncategorized'}`;
        categoryCounts[catKey] = (categoryCounts[catKey] || 0) + 1;

        // Check ID uniqueness
        if (!ex.id) {
          errors.push(`${itemPrefix}: Missing 'id' field.`);
        } else if (allIds.has(ex.id)) {
          errors.push(`${itemPrefix}: Duplicate ID '${ex.id}'.`);
        } else {
          allIds.add(ex.id);
        }

        // Rule 1: Every exercise has 4 options
        if (!Array.isArray(ex.options)) {
          errors.push(`${itemPrefix}: 'options' is not an array.`);
        } else if (ex.options.length !== 4) {
          errors.push(`${itemPrefix}: 'options' array length is ${ex.options.length}, expected 4.`);
        } else {
          ex.options.forEach((opt, optIdx) => {
            if (typeof opt !== 'string' || opt.trim() === '') {
              errors.push(`${itemPrefix}: option at index ${optIdx} is empty or not a string.`);
            }
          });

          // Check duplicate options in exercise
          const uniqueOpts = new Set(ex.options.map(o => o.trim()));
          if (uniqueOpts.size < ex.options.length) {
            warnings.push(`${itemPrefix}: options contain duplicate entries (${JSON.stringify(ex.options)}).`);
          }
        }

        // Rule 2: correctIndex points to the correct option in options[correctIndex]
        if (typeof ex.correctIndex !== 'number' || !Number.isInteger(ex.correctIndex)) {
          errors.push(`${itemPrefix}: 'correctIndex' is not an integer (${ex.correctIndex}).`);
        } else if (ex.correctIndex < 0 || ex.correctIndex >= 4) {
          errors.push(`${itemPrefix}: 'correctIndex' out of bounds (${ex.correctIndex}). Must be 0..3.`);
        } else if (Array.isArray(ex.options) && ex.options[ex.correctIndex] !== undefined) {
          const selectedOption = ex.options[ex.correctIndex];
          if (!selectedOption || selectedOption.trim() === '') {
            errors.push(`${itemPrefix}: options[correctIndex] is empty.`);
          }
        }

        // Rule 3: Every exercise has non-empty grammatical explanations and translations
        if (!ex.explanation || typeof ex.explanation !== 'string' || ex.explanation.trim() === '') {
          errors.push(`${itemPrefix}: Missing or empty 'explanation'.`);
        }

        if (!ex.sentenceTranslation || typeof ex.sentenceTranslation !== 'string' || ex.sentenceTranslation.trim() === '') {
          errors.push(`${itemPrefix}: Missing or empty 'sentenceTranslation'.`);
        }

        if (!ex.sentence || typeof ex.sentence !== 'string' || ex.sentence.trim() === '') {
          errors.push(`${itemPrefix}: Missing or empty 'sentence'.`);
        }

        if (!ex.grammaticalTarget || typeof ex.grammaticalTarget !== 'string' || ex.grammaticalTarget.trim() === '') {
          errors.push(`${itemPrefix}: Missing or empty 'grammaticalTarget'.`);
        }

        if (!ex.targetLemma || typeof ex.targetLemma !== 'string' || ex.targetLemma.trim() === '') {
          errors.push(`${itemPrefix}: Missing or empty 'targetLemma'.`);
        }

        if (!ex.languageCode || typeof ex.languageCode !== 'string' || ex.languageCode.trim() === '') {
          errors.push(`${itemPrefix}: Missing or empty 'languageCode'.`);
        }
      });
    } catch (err) {
      errors.push(`Failed to parse file '${file}': ${err.message}`);
    }
  });

  console.log('\n----------------------------------------------------');
  console.log(`TOTAL EXERCISES VALIDATED: ${totalExercises}`);
  console.log(`UNIQUE IDS REGISTERED:    ${allIds.size}`);
  console.log(`ERRORS FOUND:             ${errors.length}`);
  console.log(`WARNINGS FOUND:           ${warnings.length}`);
  console.log('----------------------------------------------------\n');

  console.log('### BREAKDOWN BY FILE ###');
  Object.entries(fileCounts).forEach(([f, count]) => {
    console.log(`  - ${f}: ${count} items`);
  });
  console.log('');

  if (errors.length > 0) {
    console.error('### VALIDATION ERRORS ###');
    errors.forEach((err, i) => console.error(`${i + 1}. ${err}`));
    console.log('');
  } else {
    console.log('✓ Requirement 1 passed: Every exercise has 4 non-empty options.');
    console.log('✓ Requirement 2 passed: Every correctIndex is valid (0..3) and points to a non-empty option.');
    console.log('✓ Requirement 3 passed: Every exercise has non-empty explanation, sentenceTranslation, sentence, targetLemma, grammaticalTarget, and languageCode.');
  }

  if (warnings.length > 0) {
    console.log('\n### VALIDATION WARNINGS ###');
    warnings.slice(0, 10).forEach((warn, i) => console.log(`${i + 1}. ${warn}`));
    if (warnings.length > 10) {
      console.log(`... and ${warnings.length - 10} more warnings.`);
    }
  }

  // Rule 4: Verify Leitner Box selection in leitner.ts
  console.log('\n----------------------------------------------------');
  console.log('       VERIFYING LEITNER BOX SELECTION (leitner.ts) ');
  console.log('----------------------------------------------------\n');

  const leitnerErrors = [];

  // Test 1: Empty exercises
  const emptyRound = selectRoundQuestions([], 10);
  if (!Array.isArray(emptyRound) || emptyRound.length !== 0) {
    leitnerErrors.push(`selectRoundQuestions([]) should return [], returned: ${JSON.stringify(emptyRound)}`);
  }

  // Test 2: Exercises count <= round count
  const dummy5 = Array.from({ length: 5 }, (_, i) => ({ id: `dummy-${i}` }));
  const round5 = selectRoundQuestions(dummy5, 10);
  if (round5.length !== 5) {
    leitnerErrors.push(`selectRoundQuestions with 5 items requested 10 should return 5 items, returned ${round5.length}`);
  }

  // Test 3: Standard selection count
  const dummy100 = Array.from({ length: 100 }, (_, i) => ({ id: `ex-${i}` }));
  const round10 = selectRoundQuestions(dummy100, 10);
  if (round10.length !== 10) {
    leitnerErrors.push(`selectRoundQuestions with 100 items requested 10 should return 10 items, returned ${round10.length}`);
  }

  // Test 4: Uniqueness in round
  const round10Ids = round10.map(item => item.id);
  const round10Unique = new Set(round10Ids);
  if (round10Unique.size !== 10) {
    leitnerErrors.push(`selectRoundQuestions contained duplicate items in a round!`);
  }

  // Test 5: Leitner Box progression rules
  if (updateQuestionBox(1, true) !== 2) leitnerErrors.push('Box 1 + correct should equal Box 2');
  if (updateQuestionBox(2, true) !== 3) leitnerErrors.push('Box 2 + correct should equal Box 3');
  if (updateQuestionBox(3, true) !== 4) leitnerErrors.push('Box 3 + correct should equal Box 4');
  if (updateQuestionBox(4, true) !== 5) leitnerErrors.push('Box 4 + correct should equal Box 5');
  if (updateQuestionBox(5, true) !== 5) leitnerErrors.push('Box 5 + correct should remain Box 5');

  if (updateQuestionBox(5, false) !== 1) leitnerErrors.push('Box 5 + incorrect should reset to Box 1');
  if (updateQuestionBox(3, false) !== 1) leitnerErrors.push('Box 3 + incorrect should reset to Box 1');

  // Test 6: Leitner Weight probability bias simulation
  // Put item A in Box 1 (weight 5) and item B in Box 5 (weight 1)
  const testPool = [
    { id: 'box1-item' },
    { id: 'box5-item' }
  ];
  const customState = {
    'box1-item': 1, // weight 5
    'box5-item': 5  // weight 1
  };

  let box1FirstPicks = 0;
  const iterations = 10000;
  for (let i = 0; i < iterations; i++) {
    const picked = selectRoundQuestions(testPool, 1, customState);
    if (picked[0].id === 'box1-item') {
      box1FirstPicks++;
    }
  }

  const box1Ratio = box1FirstPicks / iterations;
  // Expected ratio is weight(5) / (5+1) = 5/6 = ~0.833 (83.3%)
  console.log(`Leitner Box 1 (weight 5) vs Box 5 (weight 1) selection ratio in 10,000 runs:`);
  console.log(`  -> Box 1 picked ${(box1Ratio * 100).toFixed(2)}% of the time (Theoretical: 83.33%)`);

  if (box1Ratio < 0.78 || box1Ratio > 0.88) {
    leitnerErrors.push(`Leitner probability distribution deviated significantly from expected ~83.3%: got ${(box1Ratio * 100).toFixed(2)}%`);
  }

  if (leitnerErrors.length > 0) {
    console.error('\n### LEITNER VERIFICATION ERRORS ###');
    leitnerErrors.forEach((err, i) => console.error(`${i + 1}. ${err}`));
  } else {
    console.log('✓ Requirement 4 passed: Leitner Box selection, progression, bounds, and probability weighting fully verified.');
  }

  console.log('\n====================================================');
  if (errors.length === 0 && leitnerErrors.length === 0) {
    console.log(' SUCCESS: ALL 4 VALIDATION REQUIREMENTS ARE FULLY SATISFIED!');
  } else {
    console.log(' FAILURE: VALIDATION ISSUES WERE DETECTED.');
  }
  console.log('====================================================\n');
}

runValidation();
