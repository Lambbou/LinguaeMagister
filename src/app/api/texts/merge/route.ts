import { NextRequest, NextResponse } from 'next/server';
import { db, TextItem } from '@/lib/db';
import { v4 as uuidv4 } from 'uuid';

export async function POST(req: NextRequest) {
  try {
    const body = await req.json();
    const { ids, title, author } = body;

    if (!Array.isArray(ids) || ids.length < 2) {
      return NextResponse.json({ success: false, error: "Duos vel plures textus eligendi sunt ad fusionem." }, { status: 400 });
    }

    const textsToMerge: TextItem[] = [];
    for (const id of ids) {
      const text = await db.getTextById(id);
      if (!text) {
        return NextResponse.json({ success: false, error: `Textus cum id '${id}' non inventus est.` }, { status: 404 });
      }
      textsToMerge.push(text);
    }

    // Merge paragraphs from content
    const mergedParagraphs: any[] = [];
    let totalWordCount = 0;
    let hasInterlinear = false;

    for (const text of textsToMerge) {
      const parsedContent = typeof text.content === 'string' ? JSON.parse(text.content) : text.content;
      if (Array.isArray(parsedContent)) {
        mergedParagraphs.push(...parsedContent);
      }
      totalWordCount += text.wordCount || 0;
      if (text.hasInterlinear) {
        hasInterlinear = true;
      }
    }

    const firstText = textsToMerge[0];

    const mergedText: TextItem = {
      id: uuidv4(),
      title: title || firstText.title,
      author: author || firstText.author,
      sourceLanguage: firstText.sourceLanguage,
      targetLanguage: firstText.targetLanguage,
      hasInterlinear,
      wordCount: totalWordCount,
      content: JSON.stringify(mergedParagraphs)
    };

    const saved = await db.saveText(mergedText);
    if (saved) {
      return NextResponse.json({ success: true, text: mergedText });
    } else {
      throw new Error("Scribere in tabula database non potuit.");
    }
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}
