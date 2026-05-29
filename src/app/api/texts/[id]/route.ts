import { NextRequest, NextResponse } from 'next/server';
import { db } from '@/lib/db';

interface RouteParams {
  params: {
    id: string;
  };
}

// GET full text by ID
export async function GET(req: NextRequest, { params }: RouteParams) {
  try {
    const { id } = params;
    const text = await db.getTextById(id);
    if (text) {
      return NextResponse.json({ success: true, text });
    } else {
      return NextResponse.json({ success: false, error: "Textus non inventus est." }, { status: 404 });
    }
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}

// DELETE text by ID
export async function DELETE(req: NextRequest, { params }: RouteParams) {
  try {
    const { id } = params;
    const deleted = await db.deleteText(id);
    if (deleted) {
      return NextResponse.json({ success: true, message: "Textus deletus est." });
    } else {
      return NextResponse.json({ success: false, error: "Deleto textus fefellit." }, { status: 404 });
    }
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}

// PATCH to update text properties (title, author)
export async function PATCH(req: NextRequest, { params }: RouteParams) {
  try {
    const { id } = params;
    const body = await req.json();
    const { title, author } = body;

    // Fetch existing text
    const text = await db.getTextById(id);
    if (!text) {
      return NextResponse.json({ success: false, error: "Textus non inventus est." }, { status: 404 });
    }

    // Update fields
    if (title !== undefined) text.title = title;
    if (author !== undefined) text.author = author;

    const saved = await db.saveText(text);
    if (saved) {
      return NextResponse.json({ success: true, text });
    } else {
      throw new Error("Scribere in tabula database non potuit.");
    }
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}
