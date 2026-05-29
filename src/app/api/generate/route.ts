import { NextRequest, NextResponse } from 'next/server';
import { db, TextItem } from '@/lib/db';
import { generateTextFromLLM } from '@/lib/gemini';
import { v4 as uuidv4 } from 'uuid';

export async function POST(req: NextRequest) {
  try {
    const { prompt, sourceLanguage, targetLanguage, withInterlinear } = await req.json();

    if (!prompt || !sourceLanguage || !targetLanguage) {
      return NextResponse.json(
        { success: false, error: "Argumenta desunt (prompt, sourceLanguage, targetLanguage)." },
        { status: 400 }
      );
    }

    // Call Gemini API
    const generatedData = await generateTextFromLLM(
      prompt,
      sourceLanguage,
      targetLanguage,
      withInterlinear
    );

    // Calculate word count
    let wordCount = 0;
    if (Array.isArray(generatedData.content)) {
      generatedData.content.forEach((para: any) => {
        if (Array.isArray(para.tokens)) {
          wordCount += para.tokens.length;
        }
      });
    }

    const textItem: TextItem = {
      id: uuidv4(),
      title: generatedData.title || 'Generatus Textus',
      author: generatedData.author || 'Gemini',
      sourceLanguage: generatedData.sourceLanguage || sourceLanguage,
      targetLanguage: generatedData.targetLanguage || targetLanguage,
      hasInterlinear: generatedData.hasInterlinear !== undefined ? generatedData.hasInterlinear : withInterlinear,
      wordCount: wordCount,
      content: JSON.stringify(generatedData.content)
    };

    // Save to DB
    const saved = await db.saveText(textItem);
    if (!saved) {
      throw new Error("Scribere in tabula database non potuit.");
    }

    return NextResponse.json({ success: true, text: textItem });
  } catch (error: any) {
    console.error("Text generation failed:", error);
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}
