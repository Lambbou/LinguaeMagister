import fs from 'fs';
import path from 'path';
import { WeeklyPlannerState, DEFAULT_WEEKLY_PLAN } from './planner';

// Define the interface for a stored text
export interface TextItem {
  id: string;
  title: string;
  author: string;
  sourceLanguage: string;
  targetLanguage: string;
  hasInterlinear: boolean;
  wordCount: number;
  content: string; // JSON string representing the paragraphs and tokens
}

let dbInstance: any = null;
let useJsonFallback = false;

const JSON_DB_DIR = path.join(process.cwd(), 'data', 'texts');

// Helper to ensure JSON directory exists
function ensureJsonDir() {
  if (!fs.existsSync(JSON_DB_DIR)) {
    fs.mkdirSync(JSON_DB_DIR, { recursive: true });
  }
}

// Attempt to load better-sqlite3
try {
  const Database = require('better-sqlite3');
  const dbPath = path.join(process.cwd(), 'database.db');
  dbInstance = new Database(dbPath);
  
  // Create tables if they don't exist
  dbInstance.exec(`
    CREATE TABLE IF NOT EXISTS texts (
      id TEXT PRIMARY KEY,
      title TEXT NOT NULL,
      author TEXT,
      sourceLanguage TEXT NOT NULL,
      targetLanguage TEXT,
      hasInterlinear INTEGER DEFAULT 0,
      wordCount INTEGER DEFAULT 0,
      content TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS planner (
      key TEXT PRIMARY KEY,
      data TEXT NOT NULL
    );
  `);
  console.log("Successfully initialized SQLite database.");
} catch (error) {
  console.warn("better-sqlite3 not available. Falling back to JSON file-system database.");
  useJsonFallback = true;
  ensureJsonDir();
}

// Database operations
export const db = {
  // Get all texts (metadata only, or full)
  getAllTexts: async (): Promise<TextItem[]> => {
    if (!useJsonFallback && dbInstance) {
      try {
        const stmt = dbInstance.prepare('SELECT id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount FROM texts');
        const rows = stmt.all();
        return rows.map((row: any) => ({
          ...row,
          hasInterlinear: !!row.hasInterlinear,
          content: '' // Don't return full content for listing
        }));
      } catch (err) {
        console.error("SQLite query failed, falling back to JSON:", err);
      }
    }

    // JSON fallback
    ensureJsonDir();
    const files = fs.readdirSync(JSON_DB_DIR);
    const texts: TextItem[] = [];
    for (const file of files) {
      if (file.endsWith('.json')) {
        try {
          const filePath = path.join(JSON_DB_DIR, file);
          const raw = fs.readFileSync(filePath, 'utf-8');
          const data = JSON.parse(raw);
          texts.push({
            id: data.id,
            title: data.title || 'Untitled',
            author: data.author || 'Unknown',
            sourceLanguage: data.sourceLanguage || 'grc',
            targetLanguage: data.targetLanguage || 'lat',
            hasInterlinear: !!data.hasInterlinear,
            wordCount: data.wordCount || 0,
            content: '' // Don't return full content for listing
          });
        } catch (e) {
          console.error(`Error reading text file ${file}:`, e);
        }
      }
    }
    return texts;
  },

  // Get a single text by ID
  getTextById: async (id: string): Promise<TextItem | null> => {
    if (!useJsonFallback && dbInstance) {
      try {
        const stmt = dbInstance.prepare('SELECT * FROM texts WHERE id = ?');
        const row = stmt.get(id);
        if (row) {
          return {
            ...row,
            hasInterlinear: !!row.hasInterlinear
          };
        }
        return null;
      } catch (err) {
        console.error("SQLite query failed, falling back to JSON:", err);
      }
    }

    // JSON fallback
    ensureJsonDir();
    const filePath = path.join(JSON_DB_DIR, `${id}.json`);
    if (fs.existsSync(filePath)) {
      try {
        const raw = fs.readFileSync(filePath, 'utf-8');
        const data = JSON.parse(raw);
        return {
          id: data.id,
          title: data.title,
          author: data.author,
          sourceLanguage: data.sourceLanguage,
          targetLanguage: data.targetLanguage,
          hasInterlinear: !!data.hasInterlinear,
          wordCount: data.wordCount || 0,
          content: typeof data.content === 'string' ? data.content : JSON.stringify(data.content)
        };
      } catch (e) {
        console.error(`Error reading text file ${id}.json:`, e);
      }
    }
    return null;
  },

  // Insert or update a text
  saveText: async (text: TextItem): Promise<boolean> => {
    if (!useJsonFallback && dbInstance) {
      try {
        const stmt = dbInstance.prepare(`
          INSERT INTO texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content)
          VALUES (?, ?, ?, ?, ?, ?, ?, ?)
          ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            author = excluded.author,
            sourceLanguage = excluded.sourceLanguage,
            targetLanguage = excluded.targetLanguage,
            hasInterlinear = excluded.hasInterlinear,
            wordCount = excluded.wordCount,
            content = excluded.content
        `);
        stmt.run(
          text.id,
          text.title,
          text.author,
          text.sourceLanguage,
          text.targetLanguage,
          text.hasInterlinear ? 1 : 0,
          text.wordCount,
          text.content
        );
        return true;
      } catch (err) {
        console.error("SQLite insert failed, falling back to JSON:", err);
      }
    }

    // JSON fallback
    ensureJsonDir();
    const filePath = path.join(JSON_DB_DIR, `${text.id}.json`);
    try {
      const dataToSave = {
        ...text,
        content: typeof text.content === 'string' ? JSON.parse(text.content) : text.content
      };
      fs.writeFileSync(filePath, JSON.stringify(dataToSave, null, 2), 'utf-8');
      return true;
    } catch (e) {
      console.error(`Error saving text file ${text.id}.json:`, e);
      return false;
    }
  },

  // Delete a text
  deleteText: async (id: string): Promise<boolean> => {
    if (!useJsonFallback && dbInstance) {
      try {
        const stmt = dbInstance.prepare('DELETE FROM texts WHERE id = ?');
        stmt.run(id);
        return true;
      } catch (err) {
        console.error("SQLite delete failed, falling back to JSON:", err);
      }
    }

    // JSON fallback
    ensureJsonDir();
    const filePath = path.join(JSON_DB_DIR, `${id}.json`);
    if (fs.existsSync(filePath)) {
      try {
        fs.unlinkSync(filePath);
        return true;
      } catch (e) {
        console.error(`Error deleting text file ${id}.json:`, e);
        return false;
      }
    }
    return false;
  },

  // Get Weekly Planner state
  getPlannerState: async (): Promise<WeeklyPlannerState> => {
    if (!useJsonFallback && dbInstance) {
      try {
        const stmt = dbInstance.prepare('SELECT data FROM planner WHERE key = ?');
        const row = stmt.get('user_planner');
        if (row && row.data) {
          return JSON.parse(row.data);
        }
      } catch (err) {
        console.error("SQLite planner query failed, falling back to JSON:", err);
      }
    }

    // JSON fallback
    const plannerFilePath = path.join(process.cwd(), 'data', 'planner.json');
    if (fs.existsSync(plannerFilePath)) {
      try {
        const raw = fs.readFileSync(plannerFilePath, 'utf-8');
        return JSON.parse(raw);
      } catch (e) {
        console.error("Error reading planner.json:", e);
      }
    }
    return DEFAULT_WEEKLY_PLAN;
  },

  // Save Weekly Planner state
  savePlannerState: async (state: WeeklyPlannerState): Promise<boolean> => {
    if (!useJsonFallback && dbInstance) {
      try {
        const stmt = dbInstance.prepare(`
          INSERT INTO planner (key, data) VALUES (?, ?)
          ON CONFLICT(key) DO UPDATE SET data = excluded.data
        `);
        stmt.run('user_planner', JSON.stringify(state));
        return true;
      } catch (err) {
        console.error("SQLite save planner failed, falling back to JSON:", err);
      }
    }

    // JSON fallback
    const dataDir = path.join(process.cwd(), 'data');
    if (!fs.existsSync(dataDir)) {
      fs.mkdirSync(dataDir, { recursive: true });
    }
    const plannerFilePath = path.join(dataDir, 'planner.json');
    try {
      fs.writeFileSync(plannerFilePath, JSON.stringify(state, null, 2), 'utf-8');
      return true;
    } catch (e) {
      console.error("Error saving planner.json:", e);
      return false;
    }
  }
};

// Automatic seeding on initialization if empty
async function seedDatabaseIfEmpty() {
  try {
    const texts = await db.getAllTexts();
    if (texts.length === 0) {
      const seedPath = path.join(process.cwd(), 'De_Oratore_1.json');
      if (fs.existsSync(seedPath)) {
        const rawSeed = fs.readFileSync(seedPath, 'utf-8');
        const seedData = JSON.parse(rawSeed);
        
        let wordCount = 0;
        if (Array.isArray(seedData.content)) {
          seedData.content.forEach((para: any) => {
            if (Array.isArray(para.tokens)) {
              para.tokens.forEach((tok: any) => {
                if (tok.w) wordCount++;
              });
            }
          });
        }

        const seedText: TextItem = {
          id: 'cicero-de-oratore-1',
          title: seedData.title || 'De Oratore (I, 1-12)',
          author: seedData.author || 'Cicero',
          sourceLanguage: seedData.sourceLanguage || 'Latin',
          targetLanguage: seedData.targetLanguage || 'French',
          hasInterlinear: seedData.hasInterlinear !== undefined ? seedData.hasInterlinear : true,
          wordCount: wordCount,
          content: JSON.stringify(seedData.content)
        };

        await db.saveText(seedText);
        console.log("Database seeded automatically with De Oratore.");
      }
    }
  } catch (e) {
    console.error("Seeding check failed:", e);
  }
}

// Helper to recursively find all JSON files in a directory
function findJsonFiles(dir: string, fileList: string[] = []): string[] {
  if (!fs.existsSync(dir)) return fileList;
  const files = fs.readdirSync(dir);
  for (const file of files) {
    const filePath = path.join(dir, file);
    const stat = fs.statSync(filePath);
    if (stat.isDirectory()) {
      findJsonFiles(filePath, fileList);
    } else if (file.endsWith('.json')) {
      fileList.push(filePath);
    }
  }
  return fileList;
}

// Scan the data folder recursively to check if new texts are present and import them
async function scanDataDirectoryForNewTexts() {
  try {
    const dataDir = path.join(process.cwd(), 'data');
    if (!fs.existsSync(dataDir)) {
      return;
    }

    const jsonFiles = findJsonFiles(dataDir);
    let importedCount = 0;

    for (const filePath of jsonFiles) {
      try {
        const raw = fs.readFileSync(filePath, 'utf-8');
        const data = JSON.parse(raw);

        // A valid text must have content
        if (!data.content) {
          continue;
        }

        // Determine the text's ID (prioritize JSON field, fallback to filename)
        let id = data.id;
        if (!id) {
          id = path.basename(filePath, '.json');
        }

        // Check if the text is already in the database
        const existing = await db.getTextById(id);
        if (!existing) {
          // Compute wordCount if missing
          let wordCount = data.wordCount;
          if (wordCount === undefined) {
            wordCount = 0;
            if (Array.isArray(data.content)) {
              data.content.forEach((para: any) => {
                if (Array.isArray(para.tokens)) {
                  para.tokens.forEach((tok: any) => {
                    if (tok.w) wordCount++;
                  });
                }
              });
            }
          }

          const newText: TextItem = {
            id: id,
            title: data.title || 'Untitled',
            author: data.author || 'Unknown',
            sourceLanguage: data.sourceLanguage || 'grc',
            targetLanguage: data.targetLanguage || 'lat',
            hasInterlinear: data.hasInterlinear !== undefined ? !!data.hasInterlinear : false,
            wordCount: wordCount,
            content: typeof data.content === 'string' ? data.content : JSON.stringify(data.content)
          };

          await db.saveText(newText);
          console.log(`[Startup Scan] Imported new text: "${newText.title}" (ID: ${id}) from ${path.basename(filePath)}`);
          importedCount++;
        }
      } catch (fileErr) {
        console.error(`[Startup Scan] Failed to process file ${filePath}:`, fileErr);
      }
    }

    if (importedCount > 0) {
      console.log(`[Startup Scan] Completed. Imported ${importedCount} new text(s).`);
    }
  } catch (err) {
    console.error("[Startup Scan] Scanning data directory failed:", err);
  }
}

// Trigger check
seedDatabaseIfEmpty().then(() => {
  scanDataDirectoryForNewTexts();
});

