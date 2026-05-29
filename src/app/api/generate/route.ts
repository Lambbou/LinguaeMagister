import { NextRequest, NextResponse } from 'next/server';
import { db, TextItem } from '@/lib/db';
import { generateTextFromLLM } from '@/lib/gemini';
import { v4 as uuidv4 } from 'uuid';

export async function POST(req: NextRequest) {
  try {
    const body = await req.json();
    const { prompt, sourceLanguage, targetLanguage, withInterlinear, continueTextId } = body;

    if (continueTextId) {
      // Continuation mode
      const existingText = await db.getTextById(continueTextId);
      if (!existingText) {
        return NextResponse.json({ success: false, error: "Textus origo non inventus est." }, { status: 404 });
      }

      // Reconstruct raw text of existing paragraphs
      const parsedContent = typeof existingText.content === 'string' ? JSON.parse(existingText.content) : existingText.content;
      let rawText = '';
      if (Array.isArray(parsedContent)) {
        rawText = parsedContent.map((p: any) => {
          if (Array.isArray(p.tokens)) {
            return p.tokens.map((t: any) => t.w).join(' ');
          }
          return '';
        }).join('\n\n');
      }

      const continuationPrompt = `Please write a logical continuation (one or two paragraphs) of the following text in the same style and language:\n\n${rawText}`;
      
      const generatedData = await generateTextFromLLM(
        continuationPrompt,
        existingText.sourceLanguage,
        existingText.targetLanguage || 'lat',
        existingText.hasInterlinear
      );

      // Append new paragraphs
      const newParagraphs = generatedData.content || [];
      const updatedParagraphs = [...parsedContent, ...newParagraphs];

      // Calculate new word count
      let wordCount = 0;
      updatedParagraphs.forEach((para: any) => {
        if (Array.isArray(para.tokens)) {
          wordCount += para.tokens.length;
        }
      });

      // Update text
      existingText.wordCount = wordCount;
      existingText.content = JSON.stringify(updatedParagraphs);

      const saved = await db.saveText(existingText);
      if (!saved) {
        throw new Error("Scribere in tabula database non potuit.");
      }

      return NextResponse.json({ success: true, text: existingText });
    }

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
