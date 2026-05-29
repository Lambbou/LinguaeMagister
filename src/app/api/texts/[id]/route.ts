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
