use leptos::*;
use leptos_router::*;
use crate::components::{button::*, card::*, badge::*, toast::*};

#[component]
pub fn Voice() -> impl IntoView {
    let (recording, set_recording) = create_signal(false);
    let (transcriptions, set_transcriptions) = create_signal(Vec::<Transcription>::new());
    let (audio_level, set_audio_level) = create_signal(0.0);
    let (duration, set_duration) = create_signal(0);
    let (hotkey, set_hotkey) = create_signal("⌘+Shift+V".to_string());
    
    let start_recording = create_action(move |_| {
        set_recording.set(true);
        set_duration.set(0);
        // Start audio capture
        async move {
            // In real app, call API to start recording
        }
    });
    
    let stop_recording = create_action(move |_| {
        set_recording.set(false);
        // Stop and transcribe
        async move {
            // In real app, call API to stop and get transcription
            let new_transcription = Transcription {
                id: uuid::Uuid::new_v4().to_string(),
                text: "This is a sample transcription from your voice brief. It would appear here after you stop recording.".to_string(),
                timestamp: chrono::Utc::now(),
                duration: duration.get(),
                status: "completed".to_string(),
            };
            set_transcriptions.update(|t| t.insert(0, new_transcription));
        }
    });

    let toggle_recording = move |_| {
        if recording.get() {
            stop_recording.dispatch(());
        } else {
            start_recording.dispatch(());
        }
    };

    view! {
        <div class="page voice">
            <div class="page-header">
                <div>
                    <h1>"Voice Input"</h1>
                    <p class="page-subtitle">"Capture thoughts hands-free - they're transcribed and added to your Business Brain"</p>
                </div>
                <div class="page-actions">
                    <button class="btn btn-primary btn-lg" 
                        class:recording=recording 
                        on:click=toggle_recording
                        disabled=recording
                    >
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/>
                            <path d="M19 10v2a7 7 0 0 1-14 0v-2"/>
                            <line x1="12" y1="19" x2="12" y2="22"/>
                        </svg>
                        {move || if recording.get() { "Recording..." } else { "Start Recording" }}
                    </button>
                    <span class="hotkey-hint">{format!("Hotkey: {}", hotkey.get())}</span>
                </div>
            </div>
            
            <div class="voice-layout">
                <div class="voice-main">
                    <Show when=recording fallback=|| ()>
                        <div class="recording-panel">
                            <div class="recording-visualizer">
                                <div class="waveform">
                                    { (0..20).map(|i| view! {
                                        <div class="wave-bar" style=format!("height: {}%; animation-delay: {}ms", 20 + (i * 4) % 80, i * 50)></div>
                                    }).collect::<Vec<_>>() }
                                </div>
                                <div class="recording-timer">
                                    {move || format!("{:02}:{:02}", duration.get() / 60, duration.get() % 60)}
                                </div>
                            </div>
                            
                            <div class="recording-controls">
                                <button class="btn btn-danger btn-lg" on:click=toggle_recording>
                                    <svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor">
                                        <rect x="6" y="6" width="12" height="12" rx="2"/>
                                    </svg>
                                    "Stop Recording"
                                </button>
                            </div>
                            
                            <div class="recording-hint">
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <circle cx="12" cy="12" r="10"/>
                                    <path d="M12 16v-4M12 8h.01"/>
                                </svg>
                                <span>"Speak clearly. Press hotkey again or click Stop to finish."</span>
                            </div>
                        </div>
                    </Show>
                    
                    <div class="transcriptions-list">
                        <div class="section-header">
                            <h3>"Recent Transcriptions"</h3>
                            <span class="count">{transcriptions.len()}" recordings"</span>
                        </div>
                        
                        <Show when=move || transcriptions.get().is_empty() fallback=|| ()>
                            <div class="empty-state">
                                <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                    <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/>
                                    <path d="M19 10v2a7 7 0 0 1-14 0v-2"/>
                                    <line x1="12" y1="19" x2="12" y2="22"/>
                                </svg>
                                <h3>"No recordings yet"</h3>
                                <p>"Press the record button or use the hotkey to capture your first voice brief"</p>
                            </div>
                        </Show>
                        
                        <ul class="transcriptions">
                            {move || transcriptions.get().into_iter().map(|t| {
                                view! {
                                    <TranscriptionItem transcription=t/>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    </div>
                </div>
                
                <aside class="voice-sidebar">
                    <div class="card">
                        <h3>"How It Works"</h3>
                        <ol class="steps">
                            <li><strong>"Record"</strong> - Press hotkey or click record</li>
                            <li><strong>"Speak"</strong> - Capture thoughts, ideas, notes</li>
                            <li><strong>"Transcribe"</strong> - Auto-converted to text</li>
                            <li><strong>"File"</strong> - Added to brain/inbox/</li>
                            <li><strong>"Process"</strong> - Weekly review moves to proper layers</li>
                        </ol>
                    </div>
                    
                    <div class="card">
                        <h3>"Tips for Better Results"</h3>
                        <ul class="tips">
                            <li>"Speak at normal pace"</li>
                            <li>"Use a decent microphone"</li>
                            <li>"Minimize background noise"</li>
                            <li>"Structure: Topic → Details → Action items"</li>
                            <li>"Say \"new paragraph\" for formatting"</li>
                        </ul>
                    </div>
                    
                    <div class="card">
                        <h3>"Hotkey Setup"</h3>
                        <p>Default: <kbd>{hotkey.get()}</kbd></p>
                        <p class="text-sm text-muted">Configure in Settings → General → Hotkeys</p>
                    </div>
                </aside>
            </div>
        </div>
    }
}

#[derive(Clone)]
struct Transcription {
    id: String,
    text: String,
    timestamp: chrono::DateTime<chrono::Utc>,
    duration: i32,
    status: String,
}

#[component]
fn TranscriptionItem(transcription: Transcription) -> impl IntoView {
    let (expanded, set_expanded) = create_signal(false);
    
    view! {
        <li class="transcription-item">
            <div class="transcription-header" on:click=move |_| set_expanded.set(!expanded.get())>
                <div class="transcription-meta">
                    <span class="transcription-time">{transcription.timestamp.format("%b %d, %H:%M").to_string()}</span>
                    <span class="transcription-duration">{format!("{:02}:{:02}", transcription.duration / 60, transcription.duration % 60)}</span>
                    <Badge variant=transcription.status>{transcription.status}</Badge>
                </div>
                <svg class=move || format!("chevron {}", if expanded.get() { "rotated" } else { "" }) width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M6 9l6 6 6-6"/>
                </svg>
            </div>
            
            <Show when=expanded fallback=|| ()>
                <div class="transcription-content">
                    <p>{transcription.text}</p>
                    <div class="transcription-actions">
                        <button class="btn btn-ghost btn-sm">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M8 5H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-1M8 5a2 2 0 0 0 2 2h2a2 2 0 0 0 2-2M8 5a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2m0 0h2a2 2 0 0 1 2 2v3m2 4H10m0 0l3-3m-3 3l3 3"/>
                            </svg>
                            "Copy"
                        </button>
                        <button class="btn btn-ghost btn-sm">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                <polyline points="14 2 14 8 20 8"/>
                                <line x1="16" y1="13" x2="8" y2="13"/>
                                <line x1="16" y1="17" x2="8" y2="17"/>
                                <polyline points="10 9 9 9 8 9"/>
                            </svg>
                            "Add to Brain"
                        </button>
                        <button class="btn btn-ghost btn-sm danger">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <polyline points="3 6 5 6 21 6"/>
                                <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
                            </svg>
                            "Delete"
                        </button>
                    </div>
                </div>
            </Show>
        </li>
    }
}