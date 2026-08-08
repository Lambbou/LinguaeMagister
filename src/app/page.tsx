'use client';

import React, { useState, useEffect } from 'react';
import { 
  BookOpen, 
  Plus, 
  Sparkles, 
  Trash2, 
  Eye, 
  EyeOff, 
  FileText, 
  Languages,
  X,
  Loader2,
  Pencil,
  GitMerge,
  ArrowUp,
  ArrowDown,
  Home,
  Calendar,
  Award,
  Swords,
  CheckCircle2,
  Circle,
  RotateCcw,
  HelpCircle,
  Check,
  ChevronRight,
  GraduationCap,
  Layers,
  Box
} from 'lucide-react';

import { 
  LANGUAGES, 
  getLanguageLabel, 
  getSourceLanguages, 
  getTargetLanguages, 
  getDeclensionLanguages, 
  getConjugationLanguages,
  getLanguageByCode
} from '@/lib/languages';
import { WeeklyPlannerState, DayPlan, DEFAULT_WEEKLY_PLAN } from '@/lib/planner';
import { DECLENSION_EXERCISES, DeclensionExercise, getExercisesForDeclension } from '@/lib/declensionsData';
import { CONJUGATION_EXERCISES, ConjugationExercise, getExercisesForConjugation } from '@/lib/conjugationsData';
import { 
  selectRoundQuestions, 
  getQuestionBox, 
  updateQuestionBox, 
  getBoxStats, 
  LeitnerBoxStats 
} from '@/lib/leitner';

// Active tool tab types
type ActiveTab = 'home' | 'reader' | 'planner' | 'declensions' | 'conjugations';

interface TextItem {
  id: string;
  title: string;
  author: string;
  sourceLanguage: string;
  targetLanguage: string;
  hasInterlinear: boolean;
  wordCount: number;
}

interface Token {
  w: string;
  t?: string | null;
}

interface Paragraph {
  type: string;
  tokens: Token[];
}

interface DetailedText {
  id: string;
  title: string;
  author: string;
  sourceLanguage: string;
  targetLanguage: string;
  hasInterlinear: boolean;
  wordCount: number;
  content: string; // JSON string of paragraphs
}

export default function HomeApp() {
  const [activeTab, setActiveTab] = useState<ActiveTab>('home');

  // Text Reader states
  const [texts, setTexts] = useState<TextItem[]>([]);
  const [selectedText, setSelectedText] = useState<DetailedText | null>(null);
  const [parsedParagraphs, setParsedParagraphs] = useState<Paragraph[]>([]);
  const [showInterlinear, setShowInterlinear] = useState<boolean>(true);
  const [loadingList, setLoadingList] = useState<boolean>(true);
  const [loadingText, setLoadingText] = useState<boolean>(false);
  const [isGenerating, setIsGenerating] = useState<boolean>(false);
  const [isGeneratingContinuation, setIsGeneratingContinuation] = useState<boolean>(false);
  const [isGlossing, setIsGlossing] = useState<boolean>(false);
  const [isImporting, setIsImporting] = useState<boolean>(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  // Modals state
  const [isImportOpen, setIsImportOpen] = useState<boolean>(false);
  const [isGenerateOpen, setIsGenerateOpen] = useState<boolean>(false);
  const [isEditOpen, setIsEditOpen] = useState<boolean>(false);
  const [isSavingEdit, setIsSavingEdit] = useState<boolean>(false);
  const [editingTextId, setEditingTextId] = useState<string | null>(null);
  const [editTitle, setEditTitle] = useState<string>('');
  const [editAuthor, setEditAuthor] = useState<string>('');

  // Merge form state
  const [isMergeOpen, setIsMergeOpen] = useState<boolean>(false);
  const [isMerging, setIsMerging] = useState<boolean>(false);
  const [mergeSelectedIds, setMergeSelectedIds] = useState<string[]>([]);
  const [mergeTitle, setMergeTitle] = useState<string>('');
  const [mergeAuthor, setMergeAuthor] = useState<string>('');
  const [useFirstTextMeta, setUseFirstTextMeta] = useState<boolean>(true);
  const [mergeError, setMergeError] = useState<string | null>(null);

  // Import form state
  const [importMode, setImportMode] = useState<'raw' | 'json'>('raw');
  const [importTitle, setImportTitle] = useState<string>('');
  const [importAuthor, setImportAuthor] = useState<string>('');
  const [importSourceLang, setImportSourceLang] = useState<string>('grc');
  const [importTargetLang, setImportTargetLang] = useState<string>('lat');
  const [importRawText, setImportRawText] = useState<string>('');
  const [importJsonFile, setImportJsonFile] = useState<File | null>(null);
  const [importJsonError, setImportJsonError] = useState<string | null>(null);

  // Generate form state
  const [generatePrompt, setGeneratePrompt] = useState<string>('');
  const [generateSourceLang, setGenerateSourceLang] = useState<string>('grc');
  const [generateTargetLang, setGenerateTargetLang] = useState<string>('lat');
  const [generateWithInterlinear, setGenerateWithInterlinear] = useState<boolean>(true);

  // Weekly Planner state
  const [plannerState, setPlannerState] = useState<WeeklyPlannerState>(DEFAULT_WEEKLY_PLAN);
  const [loadingPlanner, setLoadingPlanner] = useState<boolean>(true);

  // Declension Game state (10 Questions Leitner Round)
  const [declLang, setDeclLang] = useState<string>('lat');
  const [declRoundExercises, setDeclRoundExercises] = useState<DeclensionExercise[]>([]);
  const [declIndex, setDeclIndex] = useState<number>(0);
  const [declSelectedOption, setDeclSelectedOption] = useState<number | null>(null);
  const [declScore, setDeclScore] = useState<number>(0);
  const [declShowResult, setDeclShowResult] = useState<boolean>(false);
  const [declGameOver, setDeclGameOver] = useState<boolean>(false);
  const [declBoxStats, setDeclBoxStats] = useState<LeitnerBoxStats>({ box1: 0, box2: 0, box3: 0, box4: 0, box5: 0 });
  const [showDeclHint, setShowDeclHint] = useState<boolean>(false);

  // Conjugation Game state (10 Questions Leitner Round)
  const [conjLang, setConjLang] = useState<string>('lat');
  const [conjRoundExercises, setConjRoundExercises] = useState<ConjugationExercise[]>([]);
  const [conjIndex, setConjIndex] = useState<number>(0);
  const [conjSelectedOption, setConjSelectedOption] = useState<number | null>(null);
  const [conjScore, setConjScore] = useState<number>(0);
  const [conjShowResult, setConjShowResult] = useState<boolean>(false);
  const [conjGameOver, setConjGameOver] = useState<boolean>(false);
  const [conjBoxStats, setConjBoxStats] = useState<LeitnerBoxStats>({ box1: 0, box2: 0, box3: 0, box4: 0, box5: 0 });
  const [showConjHint, setShowConjHint] = useState<boolean>(false);

  // Fetch texts list
  const fetchTexts = async () => {
    setLoadingList(true);
    try {
      const res = await fetch('/api/texts');
      const data = await res.json();
      if (data.success) {
        setTexts(data.texts);
      }
    } catch (e) {
      console.error("Error loading texts list:", e);
    } finally {
      setLoadingList(false);
    }
  };

  // Fetch text details
  const fetchTextDetails = async (id: string) => {
    setLoadingText(true);
    setErrorMessage(null);
    try {
      const res = await fetch(`/api/texts/${id}`);
      const data = await res.json();
      if (data.success) {
        setSelectedText(data.text);
        setParsedParagraphs(JSON.parse(data.text.content));
      } else {
        setErrorMessage(data.error || "Textus legi non potuit.");
      }
    } catch (e) {
      console.error("Error loading text details:", e);
      setErrorMessage("Errore communicationis cum systemate.");
    } finally {
      setLoadingText(false);
    }
  };

  // Fetch Planner State
  const fetchPlanner = async () => {
    setLoadingPlanner(true);
    try {
      const res = await fetch('/api/planner');
      const data = await res.json();
      if (data.success && data.planner) {
        setPlannerState(data.planner);
      }
    } catch (e) {
      console.error("Error loading planner:", e);
    } finally {
      setLoadingPlanner(false);
    }
  };

  // Save Planner State
  const savePlanner = async (newState: WeeklyPlannerState) => {
    setPlannerState(newState);
    try {
      await fetch('/api/planner', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(newState)
      });
    } catch (e) {
      console.error("Error saving planner:", e);
    }
  };

  // Start new Leitner Round for Declensions (10 Questions)
  const initDeclRound = (lang: string) => {
    const allEx = getExercisesForDeclension(lang);
    const round10 = selectRoundQuestions(allEx, 10);
    setDeclRoundExercises(round10);
    setDeclIndex(0);
    setDeclScore(0);
    setDeclSelectedOption(null);
    setDeclShowResult(false);
    setDeclGameOver(false);
    setShowDeclHint(false);
    setDeclBoxStats(getBoxStats(allEx));
  };

  // Start new Leitner Round for Conjugations (10 Questions)
  const initConjRound = (lang: string) => {
    const allEx = getExercisesForConjugation(lang);
    const round10 = selectRoundQuestions(allEx, 10);
    setConjRoundExercises(round10);
    setConjIndex(0);
    setConjScore(0);
    setConjSelectedOption(null);
    setConjShowResult(false);
    setConjGameOver(false);
    setShowConjHint(false);
    setConjBoxStats(getBoxStats(allEx));
  };

  // Load initial rounds on tab change or mount
  useEffect(() => {
    fetchTexts();
    fetchPlanner();
    initDeclRound(declLang);
    initConjRound(conjLang);
  }, []);

  // Update Declension Round when language changes
  useEffect(() => {
    initDeclRound(declLang);
  }, [declLang]);

  // Update Conjugation Round when language changes
  useEffect(() => {
    initConjRound(conjLang);
  }, [conjLang]);

  const handleEditClick = (text: TextItem, e: React.MouseEvent) => {
    e.stopPropagation();
    setEditingTextId(text.id);
    setEditTitle(text.title);
    setEditAuthor(text.author || '');
    setIsEditOpen(true);
  };

  const moveMergeItem = (index: number, direction: 'up' | 'down') => {
    const newOrder = [...mergeSelectedIds];
    if (direction === 'up' && index > 0) {
      const temp = newOrder[index];
      newOrder[index] = newOrder[index - 1];
      newOrder[index - 1] = temp;
    } else if (direction === 'down' && index < newOrder.length - 1) {
      const temp = newOrder[index];
      newOrder[index] = newOrder[index + 1];
      newOrder[index + 1] = temp;
    }
    setMergeSelectedIds(newOrder);
  };

  const handleEditSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editingTextId || !editTitle.trim()) return;

    setIsSavingEdit(true);
    try {
      const res = await fetch(`/api/texts/${editingTextId}`, {
        method: 'PATCH',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          title: editTitle,
          author: editAuthor
        })
      });
      const data = await res.json();
      if (data.success) {
        setIsEditOpen(false);
        fetchTexts();
        if (selectedText?.id === editingTextId) {
          fetchTextDetails(editingTextId);
        }
      } else {
        alert("Errore emendandi: " + data.error);
      }
    } catch (err) {
      console.error("Edit failed:", err);
      alert("Emendatio fefellit.");
    } finally {
      setIsSavingEdit(false);
    }
  };

  const handleMergeCheckboxChange = (id: string, checked: boolean) => {
    if (checked) {
      setMergeSelectedIds(prev => [...prev, id]);
    } else {
      setMergeSelectedIds(prev => prev.filter(x => x !== id));
    }
  };

  const handleMergeSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (mergeSelectedIds.length < 2) {
      setMergeError("Duos vel plures textus eligere debes.");
      return;
    }

    setIsMerging(true);
    setMergeError(null);
    try {
      const res = await fetch('/api/texts/merge', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          ids: mergeSelectedIds,
          title: mergeTitle,
          author: mergeAuthor
        })
      });
      const data = await res.json();
      if (data.success) {
        setIsMergeOpen(false);
        fetchTexts();
        fetchTextDetails(data.text.id);
      } else {
        setMergeError(data.error || "Errore fusionis.");
      }
    } catch (err: any) {
      console.error("Merge failed:", err);
      setMergeError(err.message || "Fusio fefellit.");
    } finally {
      setIsMerging(false);
    }
  };

  const handleGenerateContinuation = async () => {
    if (!selectedText) return;
    setIsGeneratingContinuation(true);
    try {
      const res = await fetch('/api/generate', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          continueTextId: selectedText.id
        })
      });
      const data = await res.json();
      if (data.success) {
        fetchTexts();
        fetchTextDetails(selectedText.id);
      } else {
        alert("Errore generandi sequentia: " + data.error);
      }
    } catch (err) {
      console.error("Continuation generation failed:", err);
      alert("Generatio sequentiarum fefellit.");
    } finally {
      setIsGeneratingContinuation(false);
    }
  };

  // Handle Text Deletion
  const handleDeleteText = async (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    if (!confirm("Visne hunc textum delere?")) return;
    
    try {
      const res = await fetch(`/api/texts/${id}`, { method: 'DELETE' });
      const data = await res.json();
      if (data.success) {
        if (selectedText?.id === id) {
          setSelectedText(null);
          setParsedParagraphs([]);
        }
        fetchTexts();
      }
    } catch (e) {
      console.error("Error deleting text:", e);
    }
  };

  // Handle JSON File selection
  const handleJsonFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setImportJsonError(null);
    const file = e.target.files?.[0];
    if (!file) {
      setImportJsonFile(null);
      return;
    }
    if (file.type !== 'application/json' && !file.name.endsWith('.json')) {
      setImportJsonError("Fasciculus non est formati JSON (.json).");
      setImportJsonFile(null);
      return;
    }
    setImportJsonFile(file);
  };

  // Handle Text Import
  const handleImportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (importMode === 'raw') {
      if (!importTitle.trim() || !importRawText.trim()) return;

      setIsImporting(true);
      try {
        const res = await fetch('/api/texts', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            title: importTitle,
            author: importAuthor,
            sourceLanguage: importSourceLang,
            targetLanguage: importTargetLang,
            rawText: importRawText
          })
        });
        const data = await res.json();
        if (data.success) {
          setIsImportOpen(false);
          setImportTitle('');
          setImportAuthor('');
          setImportRawText('');
          fetchTexts();
          fetchTextDetails(data.text.id);
        }
      } catch (e) {
        console.error("Import failed:", e);
      } finally {
        setIsImporting(false);
      }
    } else {
      if (!importJsonFile) {
        setImportJsonError("Fasciculus deligendus est.");
        return;
      }

      setIsImporting(true);
      setImportJsonError(null);
      try {
        const fileReader = new FileReader();
        fileReader.onload = async (event) => {
          try {
            const rawContent = event.target?.result as string;
            const parsed = JSON.parse(rawContent);
            
            if (!parsed.content) {
              setImportJsonError("Tabula JSON invalida: deest 'content'.");
              setIsImporting(false);
              return;
            }

            const res = await fetch('/api/texts', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(parsed)
            });
            const data = await res.json();
            if (data.success) {
              setIsImportOpen(false);
              setImportJsonFile(null);
              fetchTexts();
              fetchTextDetails(data.text.id);
            } else {
              setImportJsonError(data.error || "Errore importandi tabulam JSON.");
            }
          } catch (jsonErr) {
            console.error("JSON parsing error:", jsonErr);
            setImportJsonError("Fasciculus non potuit ut JSON legi.");
          } finally {
            setIsImporting(false);
          }
        };
        fileReader.onerror = () => {
          setImportJsonError("Errore legendi fasciculum.");
          setIsImporting(false);
        };
        fileReader.readAsText(importJsonFile);
      } catch (err: any) {
        console.error("File reading failed:", err);
        setImportJsonError(err.message || "Errore legendi fasciculum.");
        setIsImporting(false);
      }
    }
  };

  // Handle Text Generation via Gemini LLM
  const handleGenerateSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!generatePrompt.trim()) return;

    setIsGenerating(true);
    try {
      const res = await fetch('/api/generate', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          prompt: generatePrompt,
          sourceLanguage: generateSourceLang,
          targetLanguage: generateTargetLang,
          withInterlinear: generateWithInterlinear
        })
      });
      const data = await res.json();
      if (data.success) {
        setIsGenerateOpen(false);
        setGeneratePrompt('');
        fetchTexts();
        fetchTextDetails(data.text.id);
      } else {
        alert("Errore generandi: " + data.error);
      }
    } catch (e) {
      console.error("Generation failed:", e);
      alert("Generatio fefellit. Perscribe interretis nexum et clavem API.");
    } finally {
      setIsGenerating(false);
    }
  };

  // Handle Generating Glosses for an existing text
  const handleGlossText = async () => {
    if (!selectedText) return;
    setIsGlossing(true);
    try {
      const res = await fetch('/api/gloss', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          id: selectedText.id,
          targetLanguage: selectedText.targetLanguage || 'lat'
        })
      });
      const data = await res.json();
      if (data.success) {
        fetchTexts();
        fetchTextDetails(selectedText.id);
      } else {
        alert("Errore addendi glosas: " + data.error);
      }
    } catch (e) {
      console.error("Glossing failed:", e);
      alert("Glossarium fefellit. Perscribe nexum et clavem API.");
    } finally {
      setIsGlossing(false);
    }
  };

  // Declension Game Handlers (Leitner 10 Questions Session)
  const currentDecl = declRoundExercises[declIndex];

  const handleDeclOptionSelect = (optionIdx: number) => {
    if (declShowResult || !currentDecl) return;
    const isCorrect = optionIdx === currentDecl.correctIndex;
    setDeclSelectedOption(optionIdx);
    setDeclShowResult(true);
    
    // Update Leitner Box state in localStorage
    updateQuestionBox(currentDecl.id, isCorrect);
    setDeclBoxStats(getBoxStats(getExercisesForDeclension(declLang)));

    if (isCorrect) {
      setDeclScore(prev => prev + 10);
    }
  };

  const handleNextDecl = () => {
    setDeclShowResult(false);
    setDeclSelectedOption(null);
    setShowDeclHint(false);
    if (declIndex + 1 >= 10 || declIndex + 1 >= declRoundExercises.length) {
      setDeclGameOver(true);
    } else {
      setDeclIndex(prev => prev + 1);
    }
  };

  // Conjugation Game Handlers (Leitner 10 Questions Session)
  const currentConj = conjRoundExercises[conjIndex];

  const handleConjOptionSelect = (optionIdx: number) => {
    if (conjShowResult || !currentConj) return;
    const isCorrect = optionIdx === currentConj.correctIndex;
    setConjSelectedOption(optionIdx);
    setConjShowResult(true);

    // Update Leitner Box state in localStorage
    updateQuestionBox(currentConj.id, isCorrect);
    setConjBoxStats(getBoxStats(getExercisesForConjugation(conjLang)));

    if (isCorrect) {
      setConjScore(prev => prev + 10);
    }
  };

  const handleNextConj = () => {
    setConjShowResult(false);
    setConjSelectedOption(null);
    setShowConjHint(false);
    if (conjIndex + 1 >= 10 || conjIndex + 1 >= conjRoundExercises.length) {
      setConjGameOver(true);
    } else {
      setConjIndex(prev => prev + 1);
    }
  };

  // Calculate Planner Completion
  const completedDaysCount = plannerState.schedule.filter(d => d.completed).length;
  const plannerPercent = Math.round((completedDaysCount / 7) * 100);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', width: '100vw' }}>
      
      {/* Global Header Navigation */}
      <header className="global-nav">
        <div className="global-nav-brand" onClick={() => setActiveTab('home')}>
          <GraduationCap size={28} style={{ color: 'var(--accent)' }} />
          <span className="global-nav-title">Linguae Magister</span>
        </div>

        <nav className="nav-tabs">
          <button 
            className={`nav-tab ${activeTab === 'home' ? 'active' : ''}`}
            onClick={() => setActiveTab('home')}
          >
            <Home size={16} />
            <span>Atrium</span>
          </button>

          <button 
            className={`nav-tab ${activeTab === 'reader' ? 'active' : ''}`}
            onClick={() => setActiveTab('reader')}
          >
            <BookOpen size={16} />
            <span>Lectio Litterarum</span>
          </button>

          <button 
            className={`nav-tab ${activeTab === 'planner' ? 'active' : ''}`}
            onClick={() => setActiveTab('planner')}
          >
            <Calendar size={16} />
            <span>Ordo Hebdomadalis</span>
          </button>

          <button 
            className={`nav-tab ${activeTab === 'declensions' ? 'active' : ''}`}
            onClick={() => setActiveTab('declensions')}
          >
            <Award size={16} />
            <span>Ludus Declinationum</span>
          </button>

          <button 
            className={`nav-tab ${activeTab === 'conjugations' ? 'active' : ''}`}
            onClick={() => setActiveTab('conjugations')}
          >
            <Swords size={16} />
            <span>Ludus Conjugationum</span>
          </button>
        </nav>
      </header>

      {/* Main Workspace Render */}
      <div style={{ flex: 1, display: 'flex', overflow: 'hidden' }}>

        {/* 1. PORTAL DASHBOARD (home) */}
        {activeTab === 'home' && (
          <div className="portal-container">
            <div className="portal-hero">
              <h1 className="portal-title">Platforma Discendi Linguae Magister</h1>
              <p className="portal-subtitle">
                Explore classical and modern languages with interlinear readings, structured weekly schedules, and Leitner spaced-repetition games.
              </p>
            </div>

            <div className="portal-grid">
              
              {/* Card 1: Reader */}
              <div className="portal-card" onClick={() => setActiveTab('reader')}>
                <div className="portal-card-icon">
                  <BookOpen size={26} />
                </div>
                <h2 className="portal-card-title">Lectio Litterarum</h2>
                <p className="portal-card-desc">
                  Read ancient & modern texts with interlinear glosses. Import custom JSON/raw files or generate texts using Gemini LLM.
                </p>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', color: 'var(--accent)', fontWeight: 600, fontSize: '0.85rem' }}>
                  <span>Aperi Lectorem</span>
                  <ChevronRight size={16} />
                </div>
              </div>

              {/* Card 2: Planner */}
              <div className="portal-card" onClick={() => setActiveTab('planner')}>
                <div className="portal-card-icon">
                  <Calendar size={26} />
                </div>
                <h2 className="portal-card-title">Ordo Hebdomadalis</h2>
                <p className="portal-card-desc">
                  Organize your study week. Daily Latin & Ancient Greek plus dedicated days for German, Italian, Modern Greek, and revisions.
                </p>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', color: 'var(--accent)', fontWeight: 600, fontSize: '0.85rem' }}>
                  <span>{plannerPercent}% Completum</span>
                  <ChevronRight size={16} />
                </div>
              </div>

              {/* Card 3: Declensions */}
              <div className="portal-card" onClick={() => setActiveTab('declensions')}>
                <div className="portal-card-icon">
                  <Award size={26} />
                </div>
                <h2 className="portal-card-title">Ludus Declinationum</h2>
                <p className="portal-card-desc">
                  Practice noun & adjective cases with 10-question Leitner sessions (400 questions across Latin, Ancient Greek, German, Modern Greek).
                </p>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', color: 'var(--accent)', fontWeight: 600, fontSize: '0.85rem' }}>
                  <span>Incipe Sessionem</span>
                  <ChevronRight size={16} />
                </div>
              </div>

              {/* Card 4: Conjugations */}
              <div className="portal-card" onClick={() => setActiveTab('conjugations')}>
                <div className="portal-card-icon">
                  <Swords size={26} />
                </div>
                <h2 className="portal-card-title">Ludus Conjugationum</h2>
                <p className="portal-card-desc">
                  Master verb tenses and moods with 10-question Leitner sessions (500 questions across 5 languages).
                </p>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', color: 'var(--accent)', fontWeight: 600, fontSize: '0.85rem' }}>
                  <span>Incipe Sessionem</span>
                  <ChevronRight size={16} />
                </div>
              </div>

            </div>

            {/* Quick Stats & Active Plan Summary */}
            <div style={{ backgroundColor: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: '12px', padding: '1.5rem 2rem', display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <div>
                <h3 style={{ fontFamily: 'var(--font-serif)', fontSize: '1.25rem', color: 'var(--accent)', fontWeight: 700 }}>
                  Exemplum Hebdomadale (Plan Actuel)
                </h3>
                <p style={{ fontSize: '0.88rem', color: 'var(--text-muted)', marginTop: '0.25rem' }}>
                  <strong>Chaque jour :</strong> Latin 🏛️ & Grec ancien 📜 &nbsp;|&nbsp; 
                  <strong>Lun/Jeu :</strong> Allemand 🇩🇪 &nbsp;|&nbsp; 
                  <strong>Mar/Ven :</strong> Italien 🇮🇹 &nbsp;|&nbsp; 
                  <strong>Mer/Sam :</strong> Grec moderne 🇬🇷 &nbsp;|&nbsp; 
                  <strong>Dim :</strong> Révisions 📚
                </p>
              </div>

              <button className="btn btn-primary" onClick={() => setActiveTab('planner')}>
                <Calendar size={16} />
                <span>Modifier le Plan</span>
              </button>
            </div>

          </div>
        )}

        {/* 2. TEXT READER TOOL (reader) */}
        {activeTab === 'reader' && (
          <div className="app-container" style={{ flex: 1 }}>
            
            {/* Sidebar - Index Textuum */}
            <aside className="sidebar">
              <div className="sidebar-header">
                <h1 className="sidebar-title">Linguae Magister</h1>
                <div className="sidebar-subtitle">Index Textuum</div>
              </div>
              
              <div className="text-list">
                {loadingList ? (
                  <div className="empty-state">
                    <Loader2 className="animate-spin mb-2" size={24} />
                    <div>Onerando...</div>
                  </div>
                ) : texts.length === 0 ? (
                  <div className="empty-state">
                    <BookOpen className="empty-state-icon" />
                    <div className="empty-state-title">Nulli textus</div>
                    <div>Importa vel genera textum novum.</div>
                  </div>
                ) : (
                  texts.map((t) => (
                    <div 
                      key={t.id} 
                      className={`text-item ${selectedText?.id === t.id ? 'active' : ''}`}
                      onClick={() => fetchTextDetails(t.id)}
                    >
                      <div className="text-item-title">{t.title}</div>
                      <div className="text-item-author">{t.author || 'Incertus Auctor'}</div>
                      
                      <div className="text-item-meta">
                        <div className="flex gap-1">
                          <span className="badge">{getLanguageLabel(t.sourceLanguage)}</span>
                          {t.hasInterlinear && (
                            <span className="badge badge-interlinear">Interlinearia</span>
                          )}
                        </div>
                        <div className="flex gap-2">
                          <button 
                            className="text-muted hover:text-accent transition" 
                            onClick={(e) => handleEditClick(t, e)}
                            title="Emendare"
                          >
                            <Pencil size={14} />
                          </button>
                          <button 
                            className="text-muted hover:text-red-600 transition" 
                            onClick={(e) => handleDeleteText(t.id, e)}
                            title="Delere"
                          >
                            <Trash2 size={14} />
                          </button>
                        </div>
                      </div>
                    </div>
                  ))
                )}
              </div>
            </aside>

            {/* Main Content Pane */}
            <main className="main-content">
              
              {/* Top Control Bar */}
              <header className="top-bar">
                <div className="top-bar-left">
                  <button 
                    className="btn btn-primary" 
                    onClick={() => setIsImportOpen(true)}
                  >
                    <Plus size={16} />
                    <span>Importare Textum</span>
                  </button>
                  <button 
                    className="btn btn-primary" 
                    onClick={() => setIsGenerateOpen(true)}
                  >
                    <Sparkles size={16} />
                    <span>Generare Novum</span>
                  </button>
                  <button 
                    className="btn btn-primary" 
                    onClick={() => setIsMergeOpen(true)}
                  >
                    <GitMerge size={16} />
                    <span>Fondere Textus</span>
                  </button>
                </div>

                <div className="top-bar-right">
                  {selectedText && (
                    <>
                      {selectedText.hasInterlinear ? (
                        <button 
                          className="btn" 
                          onClick={() => setShowInterlinear(!showInterlinear)}
                        >
                          {showInterlinear ? <EyeOff size={16} /> : <Eye size={16} />}
                          <span>{showInterlinear ? 'Occultare Interlinearia' : 'Monstrare Interlinearia'}</span>
                        </button>
                      ) : (
                        <button 
                          className="btn" 
                          onClick={handleGlossText}
                          disabled={isGlossing}
                        >
                          {isGlossing ? (
                            <Loader2 className="animate-spin" size={16} />
                          ) : (
                            <Languages size={16} />
                          )}
                          <span>{isGlossing ? 'Glossarium agit...' : 'Addere Interlinearia'}</span>
                        </button>
                      )}
                    </>
                  )}
                </div>
              </header>

              {/* Reading Pane */}
              <section className="reading-pane">
                {loadingText ? (
                  <div className="empty-state">
                    <Loader2 className="animate-spin mb-4" size={36} />
                    <div className="empty-state-title">Legendo textum...</div>
                  </div>
                ) : selectedText ? (
                  <article className="reading-container">
                    <header className="reading-header">
                      <h2 className="reading-title">{selectedText.title}</h2>
                      <div className="reading-author">auctore {selectedText.author || 'Incerto'}</div>
                    </header>

                    <div className={`classical-text ${!showInterlinear ? 'gloss-hidden' : ''}`}>
                      {parsedParagraphs.map((para, pIdx) => (
                        <p key={pIdx} className="paragraph">
                          {para.tokens.map((tok, tIdx) => {
                            const isPunctuation = /^[.,\/#!$%\^&\*;:{}=\-_`~()?’"«»]+$/.test(tok.w);
                            return (
                              <span key={tIdx} className="word-group">
                                <span className="original-word">{tok.w}</span>
                                {tok.t && !isPunctuation && (
                                  <span className="gloss-word">{tok.t}</span>
                                )}
                              </span>
                            );
                          })}
                        </p>
                      ))}
                    </div>

                    <div style={{ marginTop: '3rem', borderTop: '1px solid var(--border-color)', paddingTop: '1.5rem', display: 'flex', justifyContent: 'center' }}>
                      <button
                        className="btn btn-primary"
                        onClick={handleGenerateContinuation}
                        disabled={isGeneratingContinuation}
                      >
                        {isGeneratingContinuation ? (
                          <Loader2 className="animate-spin" size={16} />
                        ) : (
                          <Sparkles size={16} />
                        )}
                        <span>{isGeneratingContinuation ? 'Sequentia generantur...' : 'Generare sequentia'}</span>
                      </button>
                    </div>
                  </article>
                ) : (
                  <div className="empty-state">
                    <BookOpen size={48} className="empty-state-icon" />
                    <div className="empty-state-title">Nihil textus lectus est</div>
                    <div>Elige textum ex indice ad legendum, aut novum adde.</div>
                  </div>
                )}
              </section>
            </main>
          </div>
        )}

        {/* 3. WEEKLY PLANNER TOOL (planner) */}
        {activeTab === 'planner' && (
          <div className="planner-container">
            <div className="planner-header">
              <div>
                <h1 style={{ fontFamily: 'var(--font-serif)', fontSize: '2.2rem', color: 'var(--accent)', fontWeight: 700 }}>
                  Ordo Hebdomadalis Discendi
                </h1>
                <p style={{ fontSize: '0.95rem', color: 'var(--text-muted)', marginTop: '0.25rem' }}>
                  Organisez votre semaine d'apprentissage linguistique. Latin et Grec ancien chaque jour.
                </p>
              </div>

              <button 
                className="btn"
                onClick={() => savePlanner(DEFAULT_WEEKLY_PLAN)}
                title="Restituere planum primum"
              >
                <RotateCcw size={16} />
                <span>Plan par Défaut</span>
              </button>
            </div>

            {/* Daily Always Banner */}
            <div style={{ backgroundColor: 'var(--accent-light)', border: '1px solid rgba(142,43,29,0.2)', borderRadius: '10px', padding: '1rem 1.5rem', marginBottom: '2rem', display: 'flex', alignItems: 'center', gap: '1rem' }}>
              <Sparkles size={24} style={{ color: 'var(--accent)' }} />
              <div>
                <strong style={{ color: 'var(--accent)' }}>Tous les jours (Quotidie) :</strong>
                <span style={{ marginLeft: '0.5rem', fontSize: '0.95rem', color: 'var(--text-main)' }}>
                  🏛️ Latin (Lingua Latina) &nbsp;&bull;&nbsp; 📜 Grec ancien (Lingua Graeca Antiqua)
                </span>
              </div>
            </div>

            {/* 7 Days Grid */}
            <div className="planner-grid">
              {plannerState.schedule.map((day) => (
                <div key={day.dayId} className={`planner-card ${day.completed ? 'completed' : ''}`}>
                  <div className="planner-card-header">
                    <div>
                      <div className="planner-day-name">{day.dayNameFrench}</div>
                      <div style={{ fontSize: '0.75rem', color: 'var(--text-muted)' }}>{day.dayNameLatin}</div>
                    </div>

                    <button 
                      className="btn" 
                      style={{ padding: '0.25rem 0.5rem', fontSize: '0.75rem' }}
                      onClick={() => {
                        const updated = plannerState.schedule.map(d => 
                          d.dayId === day.dayId ? { ...d, completed: !d.completed } : d
                        );
                        savePlanner({ ...plannerState, schedule: updated });
                      }}
                    >
                      {day.completed ? <CheckCircle2 size={16} style={{ color: '#2e7d32' }} /> : <Circle size={16} />}
                      <span>{day.completed ? 'Fait' : 'À faire'}</span>
                    </button>
                  </div>

                  {/* Languages Badges */}
                  <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.4rem', marginBottom: '0.75rem' }}>
                    <span className="badge badge-interlinear">🏛️ Latin</span>
                    <span className="badge badge-interlinear">📜 Grec A.</span>
                    {day.languages.map(code => {
                      if (code === 'revisions') {
                        return <span key={code} className="badge" style={{ backgroundColor: '#fff3e0', color: '#e65100' }}>📚 Révisions</span>;
                      }
                      const lang = getLanguageByCode(code);
                      return (
                        <span key={code} className="badge" style={{ backgroundColor: 'var(--accent)', color: '#fff' }}>
                          {lang ? `${lang.flagEmoji} ${lang.nameFrench}` : code}
                        </span>
                      );
                    })}
                  </div>

                  {/* Notes / Custom Goals */}
                  <p style={{ fontSize: '0.85rem', color: 'var(--text-muted)', fontStyle: 'italic', marginBottom: '0.75rem' }}>
                    "{day.customNotes}"
                  </p>
                </div>
              ))}
            </div>

          </div>
        )}

        {/* 4. DECLENSION GAME TOOL (declensions) */}
        {activeTab === 'declensions' && (
          <div className="game-container">
            
            {/* Header / Config Bar */}
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1rem' }}>
              <div>
                <h1 style={{ fontFamily: 'var(--font-serif)', fontSize: '2rem', color: 'var(--accent)', fontWeight: 700 }}>
                  Ludus Declinationum (Système Leitner)
                </h1>
                <p style={{ fontSize: '0.9rem', color: 'var(--text-muted)' }}>
                  Session de 10 questions choisies selon l'algorithme de répétition espacée.
                </p>
              </div>

              {/* Score & Leitner Stats */}
              <div style={{ display: 'flex', gap: '0.75rem' }}>
                <div style={{ backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '0.4rem 0.8rem', textAlign: 'center' }}>
                  <div style={{ fontSize: '0.7rem', color: 'var(--text-muted)', textTransform: 'uppercase' }}>Punctus</div>
                  <div style={{ fontSize: '1.25rem', fontWeight: 700, color: 'var(--accent)' }}>{declScore} / 100</div>
                </div>
              </div>
            </div>

            {/* Language Selection Tabs */}
            <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1rem' }}>
              {getDeclensionLanguages().map(lang => (
                <button
                  key={lang.code}
                  className={`btn ${declLang === lang.code ? 'btn-primary' : ''}`}
                  onClick={() => setDeclLang(lang.code)}
                >
                  <span>{lang.flagEmoji} {lang.nameFrench}</span>
                </button>
              ))}
            </div>

            {/* Leitner Boxes Progress Distribution */}
            <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1.5rem', backgroundColor: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '0.6rem 1rem' }}>
              <div style={{ fontSize: '0.8rem', fontWeight: 600, color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: '0.3rem', marginRight: '0.5rem' }}>
                <Box size={14} />
                <span>Boîtes Leitner:</span>
              </div>
              <span className="badge" style={{ backgroundColor: '#ffebee', color: '#c62828' }}>B1: {declBoxStats.box1}</span>
              <span className="badge" style={{ backgroundColor: '#fff3e0', color: '#ef6c00' }}>B2: {declBoxStats.box2}</span>
              <span className="badge" style={{ backgroundColor: '#fffde7', color: '#f57f17' }}>B3: {declBoxStats.box3}</span>
              <span className="badge" style={{ backgroundColor: '#e8f5e9', color: '#2e7d32' }}>B4: {declBoxStats.box4}</span>
              <span className="badge" style={{ backgroundColor: '#e0f2f1', color: '#00695c' }}>B5 (Maîtrisé): {declBoxStats.box5}</span>
            </div>

            {/* Game Screen */}
            {declGameOver ? (
              <div className="game-card" style={{ textAlign: 'center' }}>
                <Award size={48} style={{ color: 'var(--accent)', margin: '0 auto 1rem auto' }} />
                <h2 style={{ fontFamily: 'var(--font-serif)', fontSize: '2rem', color: 'var(--text-main)', marginBottom: '0.5rem' }}>
                  Finis Sessionis! (Session de 10 questions terminée)
                </h2>
                <p style={{ fontSize: '1.1rem', color: 'var(--text-muted)', marginBottom: '1.5rem' }}>
                  Score obtenu : <strong>{declScore} / 100 points</strong>
                </p>

                {/* Box Progress Summary */}
                <div style={{ backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '1rem', marginBottom: '1.5rem', fontStyle: 'italic', fontSize: '0.9rem' }}>
                  Les questions répondues correctement ont été promues dans la boîte Leitner supérieure. Les erreurs sont revenues en Boîte 1 pour révision prioritaire !
                </div>

                <button className="btn btn-primary" onClick={() => initDeclRound(declLang)}>
                  <RotateCcw size={16} />
                  <span>Nouvelle Session (10 Questions)</span>
                </button>
              </div>
            ) : currentDecl ? (
              <div className="game-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: '0.8rem', color: 'var(--text-muted)', textTransform: 'uppercase', letterSpacing: '0.05em' }}>
                  <span>{currentDecl.category} &bull; {currentDecl.difficulty}</span>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                    <span className="badge" style={{ backgroundColor: 'var(--accent-light)', color: 'var(--accent)', fontWeight: 600 }}>
                      📦 Boîte {getQuestionBox(currentDecl.id)}
                    </span>
                    <span>Quaestio {declIndex + 1} / 10</span>
                  </div>
                </div>

                <div className="game-sentence">
                  {currentDecl.sentence.split('____')[0]}
                  <span className="game-blank">
                    {declShowResult ? currentDecl.options[currentDecl.correctIndex] : '____'}
                  </span>
                  {currentDecl.sentence.split('____')[1]}
                </div>

                <p style={{ textAlign: 'center', fontStyle: 'italic', color: 'var(--text-muted)', fontSize: '0.95rem' }}>
                  "{currentDecl.sentenceTranslation}"
                </p>

                {/* Togglable Grammatical Target Hint */}
                <div style={{ marginTop: '0.75rem', textAlign: 'center' }}>
                  <button 
                    className="btn" 
                    style={{ padding: '0.25rem 0.65rem', fontSize: '0.78rem', display: 'inline-flex', alignItems: 'center', gap: '0.35rem' }}
                    onClick={() => setShowDeclHint(!showDeclHint)}
                  >
                    {showDeclHint ? <EyeOff size={14} /> : <Eye size={14} />}
                    <span>{showDeclHint ? 'Occultare Indicium' : 'Monstrare Indicium (Indice déclinaison)'}</span>
                  </button>
                  {showDeclHint && (
                    <div style={{ marginTop: '0.5rem', backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '6px', padding: '0.4rem 0.8rem', fontSize: '0.88rem', color: 'var(--accent)', fontWeight: 600, display: 'inline-block' }}>
                      💡 Declinaison attendue : {currentDecl.grammaticalTarget}
                    </div>
                  )}
                </div>

                {/* QCM Options */}
                <div className="qcm-grid">
                  {currentDecl.options.map((opt, idx) => {
                    let statusClass = '';
                    if (declShowResult) {
                      if (idx === currentDecl.correctIndex) statusClass = 'correct';
                      else if (idx === declSelectedOption) statusClass = 'incorrect';
                    }
                    return (
                      <button
                        key={idx}
                        className={`qcm-option ${statusClass}`}
                        onClick={() => handleDeclOptionSelect(idx)}
                        disabled={declShowResult}
                      >
                        {opt}
                      </button>
                    );
                  })}
                </div>

                {/* Explanation Box */}
                {declShowResult && (
                  <div style={{ marginTop: '1.5rem', backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '1rem 1.25rem' }}>
                    <div style={{ fontWeight: 600, color: 'var(--accent)', fontSize: '0.9rem', marginBottom: '0.25rem', display: 'flex', alignItems: 'center', gap: '0.4rem' }}>
                      <HelpCircle size={16} />
                      <span>Explicatio Grammatica:</span>
                    </div>
                    <p style={{ fontSize: '0.88rem', color: 'var(--text-main)', lineHeight: 1.45 }}>
                      {currentDecl.explanation}
                    </p>
                    <div style={{ marginTop: '1rem', display: 'flex', justifyContent: 'flex-end' }}>
                      <button className="btn btn-primary" onClick={handleNextDecl}>
                        <span>Proxima Quaestio ({declIndex + 1}/10)</span>
                        <ChevronRight size={16} />
                      </button>
                    </div>
                  </div>
                )}
              </div>
            ) : null}

          </div>
        )}

        {/* 5. CONJUGATION GAME TOOL (conjugations) */}
        {activeTab === 'conjugations' && (
          <div className="game-container">
            
            {/* Header / Config Bar */}
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1rem' }}>
              <div>
                <h1 style={{ fontFamily: 'var(--font-serif)', fontSize: '2rem', color: 'var(--accent)', fontWeight: 700 }}>
                  Ludus Conjugationum (Système Leitner)
                </h1>
                <p style={{ fontSize: '0.9rem', color: 'var(--text-muted)' }}>
                  Session de 10 questions choisies selon l'algorithme de répétition espacée.
                </p>
              </div>

              {/* Score & Leitner Stats */}
              <div style={{ display: 'flex', gap: '0.75rem' }}>
                <div style={{ backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '0.4rem 0.8rem', textAlign: 'center' }}>
                  <div style={{ fontSize: '0.7rem', color: 'var(--text-muted)', textTransform: 'uppercase' }}>Punctus</div>
                  <div style={{ fontSize: '1.25rem', fontWeight: 700, color: 'var(--accent)' }}>{conjScore} / 100</div>
                </div>
              </div>
            </div>

            {/* Language Selection Tabs */}
            <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1rem' }}>
              {getConjugationLanguages().map(lang => (
                <button
                  key={lang.code}
                  className={`btn ${conjLang === lang.code ? 'btn-primary' : ''}`}
                  onClick={() => setConjLang(lang.code)}
                >
                  <span>{lang.flagEmoji} {lang.nameFrench}</span>
                </button>
              ))}
            </div>

            {/* Leitner Boxes Progress Distribution */}
            <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1.5rem', backgroundColor: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '0.6rem 1rem' }}>
              <div style={{ fontSize: '0.8rem', fontWeight: 600, color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: '0.3rem', marginRight: '0.5rem' }}>
                <Box size={14} />
                <span>Boîtes Leitner:</span>
              </div>
              <span className="badge" style={{ backgroundColor: '#ffebee', color: '#c62828' }}>B1: {conjBoxStats.box1}</span>
              <span className="badge" style={{ backgroundColor: '#fff3e0', color: '#ef6c00' }}>B2: {conjBoxStats.box2}</span>
              <span className="badge" style={{ backgroundColor: '#fffde7', color: '#f57f17' }}>B3: {conjBoxStats.box3}</span>
              <span className="badge" style={{ backgroundColor: '#e8f5e9', color: '#2e7d32' }}>B4: {conjBoxStats.box4}</span>
              <span className="badge" style={{ backgroundColor: '#e0f2f1', color: '#00695c' }}>B5 (Maîtrisé): {conjBoxStats.box5}</span>
            </div>

            {/* Game Screen */}
            {conjGameOver ? (
              <div className="game-card" style={{ textAlign: 'center' }}>
                <Swords size={48} style={{ color: 'var(--accent)', margin: '0 auto 1rem auto' }} />
                <h2 style={{ fontFamily: 'var(--font-serif)', fontSize: '2rem', color: 'var(--text-main)', marginBottom: '0.5rem' }}>
                  Finis Sessionis! (Session de 10 questions terminée)
                </h2>
                <p style={{ fontSize: '1.1rem', color: 'var(--text-muted)', marginBottom: '1.5rem' }}>
                  Score obtenu : <strong>{conjScore} / 100 points</strong>
                </p>

                {/* Box Progress Summary */}
                <div style={{ backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '1rem', marginBottom: '1.5rem', fontSize: '0.9rem' }}>
                  Les questions répondues correctement ont été promues dans la boîte Leitner supérieure. Les erreurs sont revenues en Boîte 1 pour révision prioritaire !
                </div>

                <button className="btn btn-primary" onClick={() => initConjRound(conjLang)}>
                  <RotateCcw size={16} />
                  <span>Nouvelle Session (10 Questions)</span>
                </button>
              </div>
            ) : currentConj ? (
              <div className="game-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: '0.8rem', color: 'var(--text-muted)', textTransform: 'uppercase', letterSpacing: '0.05em' }}>
                  <span>{currentConj.category} &bull; {currentConj.grammaticalTarget}</span>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                    <span className="badge" style={{ backgroundColor: 'var(--accent-light)', color: 'var(--accent)', fontWeight: 600 }}>
                      📦 Boîte {getQuestionBox(currentConj.id)}
                    </span>
                    <span>Quaestio {conjIndex + 1} / 10</span>
                  </div>
                </div>

                <div className="game-sentence">
                  {currentConj.sentence.split('____')[0]}
                  <span className="game-blank">
                    {conjShowResult ? currentConj.options[currentConj.correctIndex] : '____'}
                  </span>
                  {currentConj.sentence.split('____')[1]}
                </div>

                <p style={{ textAlign: 'center', fontStyle: 'italic', color: 'var(--text-muted)', fontSize: '0.95rem' }}>
                  "{currentConj.sentenceTranslation}"
                </p>

                {/* Togglable Grammatical Target Hint */}
                <div style={{ marginTop: '0.75rem', textAlign: 'center' }}>
                  <button 
                    className="btn" 
                    style={{ padding: '0.25rem 0.65rem', fontSize: '0.78rem', display: 'inline-flex', alignItems: 'center', gap: '0.35rem' }}
                    onClick={() => setShowConjHint(!showConjHint)}
                  >
                    {showConjHint ? <EyeOff size={14} /> : <Eye size={14} />}
                    <span>{showConjHint ? 'Occultare Indicium' : 'Monstrare Indicium (Indice conjugaison)'}</span>
                  </button>
                  {showConjHint && (
                    <div style={{ marginTop: '0.5rem', backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '6px', padding: '0.4rem 0.8rem', fontSize: '0.88rem', color: 'var(--accent)', fontWeight: 600, display: 'inline-block' }}>
                      💡 Conjugaison attendue : {currentConj.grammaticalTarget}
                    </div>
                  )}
                </div>

                {/* QCM Options */}
                <div className="qcm-grid">
                  {currentConj.options.map((opt, idx) => {
                    let statusClass = '';
                    if (conjShowResult) {
                      if (idx === currentConj.correctIndex) statusClass = 'correct';
                      else if (idx === conjSelectedOption) statusClass = 'incorrect';
                    }
                    return (
                      <button
                        key={idx}
                        className={`qcm-option ${statusClass}`}
                        onClick={() => handleConjOptionSelect(idx)}
                        disabled={conjShowResult}
                      >
                        {opt}
                      </button>
                    );
                  })}
                </div>

                {/* Explanation Box */}
                {conjShowResult && (
                  <div style={{ marginTop: '1.5rem', backgroundColor: 'var(--accent-light)', border: '1px solid var(--border-color)', borderRadius: '8px', padding: '1rem 1.25rem' }}>
                    <div style={{ fontWeight: 600, color: 'var(--accent)', fontSize: '0.9rem', marginBottom: '0.25rem', display: 'flex', alignItems: 'center', gap: '0.4rem' }}>
                      <HelpCircle size={16} />
                      <span>Explicatio Grammatica:</span>
                    </div>
                    <p style={{ fontSize: '0.88rem', color: 'var(--text-main)', lineHeight: 1.45 }}>
                      {currentConj.explanation}
                    </p>
                    <div style={{ marginTop: '1rem', display: 'flex', justifyContent: 'flex-end' }}>
                      <button className="btn btn-primary" onClick={handleNextConj}>
                        <span>Proxima Quaestio ({conjIndex + 1}/10)</span>
                        <ChevronRight size={16} />
                      </button>
                    </div>
                  </div>
                )}
              </div>
            ) : null}

          </div>
        )}

      </div>

      {/* Modal - Importare Textum */}
      {isImportOpen && (
        <div className="modal-overlay">
          <div className="modal-content">
            <div className="modal-header">
              <h3 className="modal-title">Importare Textum</h3>
              <button className="modal-close" onClick={() => setIsImportOpen(false)}>
                <X size={20} />
              </button>
            </div>
            
            <form onSubmit={handleImportSubmit}>
              <div className="modal-body">
                <div className="form-group">
                  <label className="form-label">Modus Importandi</label>
                  <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1.25rem' }}>
                    <button
                      type="button"
                      className={`btn ${importMode === 'raw' ? 'btn-primary' : ''}`}
                      onClick={() => setImportMode('raw')}
                      style={{ flex: 1, justifyContent: 'center' }}
                    >
                      Textus Crudus
                    </button>
                    <button
                      type="button"
                      className={`btn ${importMode === 'json' ? 'btn-primary' : ''}`}
                      onClick={() => setImportMode('json')}
                      style={{ flex: 1, justifyContent: 'center' }}
                    >
                      Fasciculus JSON
                    </button>
                  </div>
                </div>

                {importMode === 'raw' ? (
                  <>
                    <div className="form-group">
                      <label className="form-label">Titulus</label>
                      <input 
                        type="text" 
                        className="form-input" 
                        value={importTitle}
                        onChange={(e) => setImportTitle(e.target.value)}
                        required
                        placeholder="Ex. De Bello Gallico"
                      />
                    </div>
                    
                    <div className="form-group">
                      <label className="form-label">Auctor</label>
                      <input 
                        type="text" 
                        className="form-input" 
                        value={importAuthor}
                        onChange={(e) => setImportAuthor(e.target.value)}
                        placeholder="Ex. Iulius Caesar"
                      />
                    </div>

                    <div style={{ display: 'flex', gap: '1rem' }}>
                      <div className="form-group" style={{ flex: 1 }}>
                        <label className="form-label">Lingua Originalis</label>
                        <select 
                          className="form-select"
                          value={importSourceLang}
                          onChange={(e) => setImportSourceLang(e.target.value)}
                        >
                          {getSourceLanguages().map(l => (
                            <option key={l.code} value={l.code}>{l.flagEmoji} {l.nameFrench}</option>
                          ))}
                        </select>
                      </div>
                      <div className="form-group" style={{ flex: 1 }}>
                        <label className="form-label">Lingua Glossarum</label>
                        <select 
                          className="form-select"
                          value={importTargetLang}
                          onChange={(e) => setImportTargetLang(e.target.value)}
                        >
                          {getTargetLanguages().map(l => (
                            <option key={l.code} value={l.code}>{l.flagEmoji} {l.nameFrench}</option>
                          ))}
                        </select>
                      </div>
                    </div>

                    <div className="form-group">
                      <label className="form-label">Contenta Textus</label>
                      <textarea 
                        className="form-textarea" 
                        value={importRawText}
                        onChange={(e) => setImportRawText(e.target.value)}
                        required
                        placeholder="Scribe vel crusta textum hic..."
                      />
                    </div>
                  </>
                ) : (
                  <div className="form-group">
                    <label className="form-label">Fasciculus JSON</label>
                    <input
                      type="file"
                      accept=".json"
                      className="form-input"
                      onChange={handleJsonFileChange}
                      style={{ display: 'none' }}
                      id="json-file-input"
                    />
                    <label
                      htmlFor="json-file-input"
                      className="btn"
                      style={{
                        display: 'flex',
                        flexDirection: 'column',
                        alignItems: 'center',
                        justifyContent: 'center',
                        border: '2px dashed var(--border-color)',
                        borderRadius: '8px',
                        padding: '2rem 1.5rem',
                        cursor: 'pointer',
                        backgroundColor: 'var(--bg-main)',
                        textAlign: 'center',
                        width: '100%',
                        minHeight: '140px'
                      }}
                    >
                      <FileText size={32} style={{ color: 'var(--text-muted)', marginBottom: '0.5rem' }} />
                      <span style={{ fontWeight: 600 }}>Fasciculum JSON elige</span>
                      <span style={{ fontSize: '0.75rem', color: 'var(--text-muted)', marginTop: '0.25rem' }}>
                        Formatum patrium Linguae Magister (.json)
                      </span>
                    </label>
                    {importJsonFile && (
                      <div style={{ marginTop: '0.75rem', fontSize: '0.85rem', display: 'flex', alignItems: 'center', gap: '0.5rem', color: 'var(--text-main)' }}>
                        <FileText size={16} style={{ color: 'var(--accent)' }} />
                        <span><strong>Fasciculus delectus:</strong> {importJsonFile.name}</span>
                      </div>
                    )}
                    {importJsonError && (
                      <div style={{ marginTop: '0.5rem', fontSize: '0.8rem', color: 'var(--text-gloss)', fontWeight: 500 }}>
                        ⚠️ {importJsonError}
                      </div>
                    )}
                  </div>
                )}
              </div>

              <div className="modal-footer">
                <button type="button" className="btn" onClick={() => setIsImportOpen(false)}>
                  Dimittere
                </button>
                <button 
                  type="submit" 
                  className="btn btn-primary" 
                  disabled={isImporting || (importMode === 'json' && !importJsonFile)}
                >
                  {isImporting ? <Loader2 className="animate-spin" size={14} /> : null}
                  <span>Servare</span>
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Modal - Generare Novum Textum (Gemini) */}
      {isGenerateOpen && (
        <div className="modal-overlay">
          <div className="modal-content">
            <div className="modal-header">
              <h3 className="modal-title">Generare Novum Textum</h3>
              <button className="modal-close" onClick={() => setIsGenerateOpen(false)}>
                <X size={20} />
              </button>
            </div>
            
            <form onSubmit={handleGenerateSubmit}>
              <div className="modal-body">
                <div className="form-group">
                  <label className="form-label">Argumentum Textus Desiderati</label>
                  <textarea 
                    className="form-textarea" 
                    value={generatePrompt}
                    onChange={(e) => setGeneratePrompt(e.target.value)}
                    required
                    placeholder="Ex. A short fable about a fox and a grape in the style of Aesop..."
                  />
                </div>

                <div style={{ display: 'flex', gap: '1rem' }}>
                  <div className="form-group" style={{ flex: 1 }}>
                    <label className="form-label">Lingua Originalis</label>
                    <select 
                      className="form-select"
                      value={generateSourceLang}
                      onChange={(e) => setGenerateSourceLang(e.target.value)}
                    >
                      {getSourceLanguages().map(l => (
                        <option key={l.code} value={l.code}>{l.flagEmoji} {l.nameFrench}</option>
                      ))}
                    </select>
                  </div>
                  <div className="form-group" style={{ flex: 1 }}>
                    <label className="form-label">Lingua Glossarum</label>
                    <select 
                      className="form-select"
                      value={generateTargetLang}
                      onChange={(e) => setGenerateTargetLang(e.target.value)}
                    >
                      {getTargetLanguages().map(l => (
                        <option key={l.code} value={l.code}>{l.flagEmoji} {l.nameFrench}</option>
                      ))}
                    </select>
                  </div>
                </div>

                <div className="form-group" style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', marginTop: '1rem' }}>
                  <input 
                    type="checkbox" 
                    id="withInterlinear" 
                    checked={generateWithInterlinear}
                    onChange={(e) => setGenerateWithInterlinear(e.target.checked)}
                    style={{ width: '16px', height: '16px' }}
                  />
                  <label htmlFor="withInterlinear" className="form-label" style={{ margin: 0, cursor: 'pointer' }}>
                    Interlinearia confestim addere
                  </label>
                </div>
              </div>

              <div className="modal-footer">
                <button type="button" className="btn" onClick={() => setIsGenerateOpen(false)}>
                  Dimittere
                </button>
                <button type="submit" className="btn btn-primary" disabled={isGenerating}>
                  {isGenerating ? <Loader2 className="animate-spin" size={14} /> : null}
                  <span>Generare</span>
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Modal - Emendare Textum */}
      {isEditOpen && (
        <div className="modal-overlay">
          <div className="modal-content">
            <div className="modal-header">
              <h3 className="modal-title">Emendare Textum</h3>
              <button className="modal-close" onClick={() => setIsEditOpen(false)}>
                <X size={20} />
              </button>
            </div>
            
            <form onSubmit={handleEditSubmit}>
              <div className="modal-body">
                <div className="form-group">
                  <label className="form-label">Titulus</label>
                  <input 
                    type="text" 
                    className="form-input" 
                    value={editTitle}
                    onChange={(e) => setEditTitle(e.target.value)}
                    required
                    placeholder="Ex. De Bello Gallico"
                  />
                </div>
                
                <div className="form-group">
                  <label className="form-label">Auctor</label>
                  <input 
                    type="text" 
                    className="form-input" 
                    value={editAuthor}
                    onChange={(e) => setEditAuthor(e.target.value)}
                    placeholder="Ex. Iulius Caesar"
                  />
                </div>
              </div>

              <div className="modal-footer">
                <button type="button" className="btn" onClick={() => setIsEditOpen(false)}>
                  Dimittere
                </button>
                <button type="submit" className="btn btn-primary" disabled={isSavingEdit}>
                  {isSavingEdit ? <Loader2 className="animate-spin" size={14} /> : null}
                  <span>Servare</span>
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Modal - Fondere Textus */}
      {isMergeOpen && (
        <div className="modal-overlay">
          <div className="modal-content" style={{ width: '750px', maxWidth: '95%' }}>
            <div className="modal-header">
              <h3 className="modal-title">Fondere Textus</h3>
              <button className="modal-close" onClick={() => setIsMergeOpen(false)}>
                <X size={20} />
              </button>
            </div>
            
            <form onSubmit={handleMergeSubmit}>
              <div className="modal-body" style={{ display: 'flex', gap: '1.5rem', maxHeight: '60vh', overflowY: 'auto' }}>
                {/* Left Column: List of All Texts to Select */}
                <div style={{ flex: 1, borderRight: '1px solid var(--border-color)', paddingRight: '1.5rem' }}>
                  <h4 className="form-label" style={{ marginBottom: '0.75rem' }}>Textus Selecti</h4>
                  <div style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem', maxHeight: '350px', overflowY: 'auto', paddingRight: '0.5rem' }}>
                    {texts.map(t => (
                      <label key={t.id} style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', padding: '0.5rem', border: '1px solid var(--border-color)', borderRadius: '6px', cursor: 'pointer', backgroundColor: 'var(--bg-main)', fontSize: '0.9rem' }}>
                        <input
                          type="checkbox"
                          checked={mergeSelectedIds.includes(t.id)}
                          onChange={(e) => handleMergeCheckboxChange(t.id, e.target.checked)}
                          style={{ width: '16px', height: '16px', cursor: 'pointer' }}
                        />
                        <div style={{ flex: 1, minWidth: 0 }}>
                          <div style={{ fontWeight: 600, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{t.title}</div>
                          <div style={{ fontSize: '0.75rem', color: 'var(--text-muted)' }}>{t.author || 'Incertus'}</div>
                        </div>
                      </label>
                    ))}
                  </div>
                </div>

                {/* Right Column: Order of Merge and Meta Options */}
                <div style={{ flex: 1.2, display: 'flex', flexDirection: 'column', gap: '1rem' }}>
                  <div>
                    <h4 className="form-label">Ordo Fusionis (duo vel plures)</h4>
                    {mergeSelectedIds.length === 0 ? (
                      <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)', fontStyle: 'italic', padding: '1rem 0' }}>
                        Elige textus ex indice sinistro...
                      </div>
                    ) : (
                      <div style={{ display: 'flex', flexDirection: 'column', gap: '0.35rem', maxHeight: '180px', overflowY: 'auto', margin: '0.5rem 0', border: '1px solid var(--border-color)', borderRadius: '6px', padding: '0.5rem', backgroundColor: 'var(--bg-main)' }}>
                        {mergeSelectedIds.map((id, index) => {
                          const text = texts.find(t => t.id === id);
                          return (
                            <div key={id} style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', padding: '0.25rem 0.5rem', backgroundColor: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: '4px', fontSize: '0.85rem' }}>
                              <span style={{ fontWeight: 600, color: 'var(--accent)' }}>{index + 1}.</span>
                              <span style={{ flex: 1, minWidth: 0, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                                {text?.title}
                              </span>
                              <div style={{ display: 'flex', gap: '0.25rem' }}>
                                <button
                                  type="button"
                                  className="btn"
                                  style={{ padding: '0.15rem 0.3rem', fontSize: '0.7rem' }}
                                  disabled={index === 0}
                                  onClick={() => moveMergeItem(index, 'up')}
                                >
                                  <ArrowUp size={12} />
                                </button>
                                <button
                                  type="button"
                                  className="btn"
                                  style={{ padding: '0.15rem 0.3rem', fontSize: '0.7rem' }}
                                  disabled={index === mergeSelectedIds.length - 1}
                                  onClick={() => moveMergeItem(index, 'down')}
                                >
                                  <ArrowDown size={12} />
                                </button>
                              </div>
                            </div>
                          );
                        })}
                      </div>
                    )}
                  </div>

                  <div style={{ borderTop: '1px solid var(--border-color)', paddingTop: '0.75rem' }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', marginBottom: '0.75rem' }}>
                      <input
                        type="checkbox"
                        id="useFirstTextMeta"
                        checked={useFirstTextMeta}
                        onChange={(e) => setUseFirstTextMeta(e.target.checked)}
                        style={{ width: '16px', height: '16px', cursor: 'pointer' }}
                      />
                      <label htmlFor="useFirstTextMeta" style={{ fontSize: '0.85rem', fontWeight: 600, cursor: 'pointer', color: 'var(--text-main)' }}>
                        Utere titulo et auctore primi textus
                      </label>
                    </div>

                    <div className="form-group" style={{ marginBottom: '0.75rem' }}>
                      <label className="form-label" style={{ fontSize: '0.75rem' }}>Titulus Textus Novi</label>
                      <input
                        type="text"
                        className="form-input"
                        value={mergeTitle}
                        onChange={(e) => setMergeTitle(e.target.value)}
                        required
                        disabled={useFirstTextMeta}
                        placeholder={useFirstTextMeta ? "Automaticus..." : "Ex. Opera Philosophica"}
                      />
                    </div>

                    <div className="form-group" style={{ marginBottom: '0' }}>
                      <label className="form-label" style={{ fontSize: '0.75rem' }}>Auctor Textus Novi</label>
                      <input
                        type="text"
                        className="form-input"
                        value={mergeAuthor}
                        onChange={(e) => setMergeAuthor(e.target.value)}
                        disabled={useFirstTextMeta}
                        placeholder={useFirstTextMeta ? "Automaticus..." : "Ex. Cicero & Seneca"}
                      />
                    </div>
                  </div>

                  {mergeError && (
                    <div style={{ fontSize: '0.8rem', color: 'var(--text-gloss)', fontWeight: 500, marginTop: '0.25rem' }}>
                      ⚠️ {mergeError}
                    </div>
                  )}
                </div>
              </div>

              <div className="modal-footer">
                <button type="button" className="btn" onClick={() => setIsMergeOpen(false)}>
                  Dimittere
                </button>
                <button 
                  type="submit" 
                  className="btn btn-primary" 
                  disabled={isMerging || mergeSelectedIds.length < 2}
                >
                  {isMerging ? <Loader2 className="animate-spin" size={14} /> : null}
                  <GitMerge size={14} />
                  <span>Fondere</span>
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

    </div>
  );
}
