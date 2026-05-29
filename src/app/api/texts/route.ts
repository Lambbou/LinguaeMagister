import { NextRequest, NextResponse } from 'next/server';
import { db, TextItem } from '@/lib/db';
import { v4 as uuidv4 } from 'uuid';

// Helper to segment raw text into tokens
function parseRawTextToTokens(rawText: string) {
  // Split by double newlines or single newlines that look like paragraphs
  const paragraphs = rawText
    .split(/\n\s*\n/)
    .map(p => p.trim())
    .filter(p => p.length > 0);

  return paragraphs.map(p => {
    // Split words by space, keeping punctuation attached
    const words = p.split(/\s+/).filter(w => w.length > 0);
    const tokens = words.map(w => ({
      w: w,
      t: null
    }));
    return {
      type: "paragraph",
      tokens: tokens
    };
  });
}

// GET all texts
export async function GET() {
  try {
    const texts = await db.getAllTexts();
    return NextResponse.json({ success: true, texts });
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}

// POST new text (raw import or JSON import)
export async function POST(req: NextRequest) {
  try {
    const contentType = req.headers.get('content-type') || '';
    let textItem: TextItem;

    if (contentType.includes('application/json')) {
      const body = await req.json();
      
      // If it's a raw text upload wrapped in JSON
      if (body.rawText) {
        const parsedContent = parseRawTextToTokens(body.rawText);
        let wordCount = 0;
        parsedContent.forEach(p => wordCount += p.tokens.length);

        textItem = {
          id: body.id || uuidv4(),
          title: body.title || 'Innominatus Textus',
          author: body.author || 'Incertus',
          sourceLanguage: body.sourceLanguage || 'grc',
          targetLanguage: body.targetLanguage || 'lat',
          hasInterlinear: false,
          wordCount: wordCount,
          content: JSON.stringify(parsedContent)
        };
      } else {
        // Direct structured JSON import
        let wordCount = 0;
        if (Array.isArray(body.content)) {
          body.content.forEach((p: any) => {
            if (Array.isArray(p.tokens)) {
              wordCount += p.tokens.length;
            }
          });
        }

        textItem = {
          id: body.id || uuidv4(),
          title: body.title || 'Innominatus Textus',
          author: body.author || 'Incertus',
          sourceLanguage: body.sourceLanguage || 'grc',
          targetLanguage: body.targetLanguage || 'lat',
          hasInterlinear: body.hasInterlinear !== undefined ? body.hasInterlinear : false,
          wordCount: wordCount,
          content: typeof body.content === 'string' ? body.content : JSON.stringify(body.content)
        };
      }
    } else {
      // Raw txt body
      const rawText = await req.text();
      const parsedContent = parseRawTextToTokens(rawText);
      let wordCount = 0;
      parsedContent.forEach(p => wordCount += p.tokens.length);

      textItem = {
        id: uuidv4(),
        title: 'Importatus Textus',
        author: 'Incertus',
        sourceLanguage: 'grc',
        targetLanguage: 'lat',
        hasInterlinear: false,
        wordCount: wordCount,
        content: JSON.stringify(parsedContent)
      };
    }

    const saved = await db.saveText(textItem);
    if (saved) {
      return NextResponse.json({ success: true, text: textItem });
    } else {
      throw new Error("Scribere in tabula database non potuit.");
    }
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}
