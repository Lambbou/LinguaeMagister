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
  ArrowDown
} from 'lucide-react';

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

export default function Home() {
  // Lists and selected item states
  const [texts, setTexts] = useState<TextItem[]>([]);
  const [selectedText, setSelectedText] = useState<DetailedText | null>(null);
  const [parsedParagraphs, setParsedParagraphs] = useState<Paragraph[]>([]);
  
  // UI preferences
  const [showInterlinear, setShowInterlinear] = useState<boolean>(true);
  
  // Loading states
  const [loadingList, setLoadingList] = useState<boolean>(true);
  const [loadingText, setLoadingText] = useState<boolean>(false);
  const [isGenerating, setIsGenerating] = useState<boolean>(false);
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

  // Continuation generation state
  const [isGeneratingContinuation, setIsGeneratingContinuation] = useState<boolean>(false);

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

  // Language names helper
  const getLanguageLabel = (code: string) => {
    switch (code?.toLowerCase()) {
      case 'grc': return 'Lingua Graeca';
      case 'lat': return 'Lingua Latina';
      case 'fra': return 'Français';
      case 'eng': return 'English';
      case 'greek': return 'Lingua Graeca';
      case 'latin': return 'Lingua Latina';
      case 'french': return 'Français';
      case 'english': return 'English';
      default: return code || 'Inconnu';
    }
  };

  // Fetch all texts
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

  // Load texts on mount
  useEffect(() => {
    fetchTexts();
  }, []);

  // Reset import modal state on close
  useEffect(() => {
    if (!isImportOpen) {
      setImportJsonFile(null);
      setImportJsonError(null);
      setImportMode('raw');
    }
  }, [isImportOpen]);

  // Reset edit modal state on close
  useEffect(() => {
    if (!isEditOpen) {
      setEditingTextId(null);
      setEditTitle('');
      setEditAuthor('');
      setIsSavingEdit(false);
    }
  }, [isEditOpen]);

  // Reset merge modal state on close
  useEffect(() => {
    if (!isMergeOpen) {
      setMergeSelectedIds([]);
      setMergeTitle('');
      setMergeAuthor('');
      setUseFirstTextMeta(true);
      setMergeError(null);
      setIsMerging(false);
    }
  }, [isMergeOpen]);

  // Auto-fill merge metadata from first selected text if option is checked
  useEffect(() => {
    if (useFirstTextMeta && mergeSelectedIds.length > 0) {
      const firstText = texts.find(t => t.id === mergeSelectedIds[0]);
      if (firstText) {
        setMergeTitle(firstText.title);
        setMergeAuthor(firstText.author || 'Incertus');
      }
    } else if (useFirstTextMeta && mergeSelectedIds.length === 0) {
      setMergeTitle('');
      setMergeAuthor('');
    }
  }, [useFirstTextMeta, mergeSelectedIds, texts]);

  // Reorder merge items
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

  const handleEditClick = (text: TextItem, e: React.MouseEvent) => {
    e.stopPropagation();
    setEditingTextId(text.id);
    setEditTitle(text.title);
    setEditAuthor(text.author || '');
    setIsEditOpen(true);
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
          // Clear fields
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
      // JSON mode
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
            
            // Validate parsed data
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

  return (
    <div className="app-container">
      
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
                          <option value="grc">Lingua Graeca</option>
                          <option value="lat">Lingua Latina</option>
                        </select>
                      </div>
                      <div className="form-group" style={{ flex: 1 }}>
                        <label className="form-label">Lingua Glossarum</label>
                        <select 
                          className="form-select"
                          value={importTargetLang}
                          onChange={(e) => setImportTargetLang(e.target.value)}
                        >
                          <option value="lat">Lingua Latina</option>
                          <option value="fra">Français</option>
                          <option value="eng">English</option>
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
                      <option value="Ancient Greek">Lingua Graeca</option>
                      <option value="Latin">Lingua Latina</option>
                    </select>
                  </div>
                  <div className="form-group" style={{ flex: 1 }}>
                    <label className="form-label">Lingua Glossarum</label>
                    <select 
                      className="form-select"
                      value={generateTargetLang}
                      onChange={(e) => setGenerateTargetLang(e.target.value)}
                    >
                      <option value="Latin">Lingua Latina</option>
                      <option value="French">Français</option>
                      <option value="English">English</option>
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
