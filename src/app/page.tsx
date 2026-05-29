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
  Loader2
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

  // Import form state
  const [importTitle, setImportTitle] = useState<string>('');
  const [importAuthor, setImportAuthor] = useState<string>('');
  const [importSourceLang, setImportSourceLang] = useState<string>('grc');
  const [importTargetLang, setImportTargetLang] = useState<string>('lat');
  const [importRawText, setImportRawText] = useState<string>('');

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

  // Handle Text Import
  const handleImportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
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
                  <button 
                    className="text-muted hover:text-red-600 transition" 
                    onClick={(e) => handleDeleteText(t.id, e)}
                    title="Delere"
                  >
                    <Trash2 size={14} />
                  </button>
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
              </div>

              <div className="modal-footer">
                <button type="button" className="btn" onClick={() => setIsImportOpen(false)}>
                  Dimittere
                </button>
                <button type="submit" className="btn btn-primary" disabled={isImporting}>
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

    </div>
  );
}
