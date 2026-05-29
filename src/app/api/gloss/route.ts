import { NextRequest, NextResponse } from 'next/server';
import { db, TextItem } from '@/lib/db';
import { generateGlossesForTokens } from '@/lib/gemini';

export async function POST(req: NextRequest) {
  try {
    const { id, targetLanguage } = await req.json();

    if (!id) {
      return NextResponse.json({ success: false, error: "Identificator (id) deest." }, { status: 400 });
    }

    // Load text from database
    const textItem = await db.getTextById(id);
    if (!textItem) {
      return NextResponse.json({ success: false, error: "Textus non inventus est." }, { status: 404 });
    }

    const originalContent = JSON.parse(textItem.content);
    
    // Flatten tokens to send to LLM
    const flatTokens: { w: string; t?: string | null }[] = [];
    originalContent.forEach((para: any) => {
      if (Array.isArray(para.tokens)) {
        para.tokens.forEach((tok: any) => {
          flatTokens.push(tok);
        });
      }
    });

    if (flatTokens.length === 0) {
      return NextResponse.json({ success: false, error: "Textus vacuus est." }, { status: 400 });
    }

    const tLang = targetLanguage || textItem.targetLanguage || 'lat';

    // Generate glosses via Gemini REST API
    const generatedGlosses = await generateGlossesForTokens(
      flatTokens,
      textItem.sourceLanguage,
      tLang
    );

    // Map glosses back to original layout
    let glossIndex = 0;
    const updatedContent = originalContent.map((para: any) => {
      if (Array.isArray(para.tokens)) {
        const newTokens = para.tokens.map((tok: any) => {
          const matchingGloss = generatedGlosses[glossIndex++];
          return {
            w: tok.w,
            t: matchingGloss ? matchingGloss.t : null
          };
        });
        return {
          ...para,
          tokens: newTokens
        };
      }
      return para;
    });

    const updatedTextItem: TextItem = {
      ...textItem,
      targetLanguage: tLang,
      hasInterlinear: true,
      content: JSON.stringify(updatedContent)
    };

    // Save back to DB
    const saved = await db.saveText(updatedTextItem);
    if (!saved) {
      throw new Error("Scribere in tabula database non potuit.");
    }

    return NextResponse.json({ success: true, text: updatedTextItem });
  } catch (error: any) {
    console.error("Glosses generation failed:", error);
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}
