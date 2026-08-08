import { NextRequest, NextResponse } from 'next/server';
import { db } from '@/lib/db';

export async function GET() {
  try {
    const planner = await db.getPlannerState();
    return NextResponse.json({ success: true, planner });
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}

export async function POST(req: NextRequest) {
  try {
    const plannerState = await req.json();
    const saved = await db.savePlannerState(plannerState);
    if (saved) {
      return NextResponse.json({ success: true, planner: plannerState });
    } else {
      throw new Error("Pondus servari non potuit.");
    }
  } catch (error: any) {
    return NextResponse.json({ success: false, error: error.message }, { status: 500 });
  }
}
