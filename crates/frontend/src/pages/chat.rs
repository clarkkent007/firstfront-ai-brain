use leptos::*;
use leptos_router::*;
use crate::components::{button::*, input::*, toast::*};

#[component]
pub fn Chat() -> impl IntoView {
    let (messages, set_messages) = create_signal(vec![
        ChatMessage { role: "assistant".to_string(), content: "Hello! I have full access to your Business Brain. What would you like to work on today?".to_string(), timestamp: chrono::Utc::now() },
    ]);
    let (input, set_input) = create_signal(String::new());
    let (sending, set_sending) = create_signal(false);
    let (model, set_model) = create_signal("llama3.1:70b".to_string());
    let (temperature, set_temperature) = create_signal(0.7);
    let (use_brain, set_use_brain) = create_signal(true);
    
    let send_message = create_action(move |_| {
        let user_msg = input.get();
        if user_msg.trim().is_empty() { return; }
        
        let mut msgs = messages.get();
        msgs.push(ChatMessage { role: "user".to_string(), content: user_msg.clone(), timestamp: chrono::Utc::now() });
        set_messages.set(msgs);
        set_input.set(String::new());
        set_sending.set(true);
        
        // Simulate AI response
        async move {
            gloo::timers::future::TimeoutFuture::new(1500).await;
            let mut msgs = messages.get();
            msgs.push(ChatMessage { 
                role: "assistant".to_string(), 
                content: format!("I'll help you with: \"{}\". Based on your Business Brain context (ICP: {}, Voice: {}, SOPs: {}), here's my response...", 
                    user_msg, "B2B SaaS $1-10M ARR", "Expert, Direct, Practical", "37 documented"),
                timestamp: chrono::Utc::now() 
            });
            set_messages.set(msgs);
            set_sending.set(false);
        }
    });

    view! {
        <div class="page chat">
            <div class="chat-layout">
                <div class="chat-sidebar">
                    <div class="chat-header">
                        <h3>"Conversations"</h3>
                        <button class="btn btn-ghost btn-sm" title="New chat">
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M12 5v14M5 12h14"/>
                            </svg>
                        </button>
                    </div>
                    <div class="conversation-list">
                        <div class="conversation-item active">
                            <div class="conv-info">
                                <span class="conv-title">"Q4 Planning"</span>
                                <span class="conv-preview">"Revenue targets, hiring plan..."</span>
                            </div>
                            <span class="conv-time">"Today"</span>
                        </div>
                        <div class="conversation-item">
                            <div class="conv-info">
                                <span class="conv-title">"Cold Email Campaign"</span>
                                <span class="conv-preview">"Series A SaaS outreach sequence"</span>
                            </div>
                            <span class="conv-time">"Yesterday"</span>
                        </div>
                        <div class="conversation-item">
                            <div class="conv-info">
                                <span class="conv-title">"Brain Context Review"</span>
                                <span class="conv-preview">"Updated ICP and pricing"</span>
                            </div>
                            <span class="conv-time">"2 days ago"</span>
                        </div>
                    </div>
                    <button class="btn btn-secondary btn-sm" style="width: 100%; margin-top: 1rem;">
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "New Conversation"
                    </button>
                </div>
                
                <div class="chat-main">
                    <div class="chat-messages">
                        {move || messages.get().into_iter().map(|msg| {
                            view! { <ChatMessageView message=msg/> }
                        }).collect::<Vec<_>>()}
                        <Show when=sending>
                            <div class="message assistant typing">
                                <div class="message-avatar">"AI"</div>
                                <div class="message-content">
                                    <div class="typing-indicator">
                                        <span></span><span></span><span></span>
                                    </div>
                                </div>
                            </div>
                        </Show>
                    </div>
                    
                    <div class="chat-input-area">
                        <div class="chat-options">
                            <label class="option-toggle">
                                <input type="checkbox" checked=use_brain on:change=move |ev| set_use_brain.set(event_target_checked(&ev))/>
                                <span>"Use Business Brain"</span>
                            </label>
                            <label class="option-toggle">
                                <input type="checkbox" checked=true/>
                                <span>"Stream Response"</span>
                            </label>
                        </div>
                        
                        <div class="input-wrapper">
                            <textarea
                                class="chat-input"
                                value=input
                                on:input=move |ev| set_input.set(event_target_value(&ev))
                                on:keydown=move |ev| {
                                    if ev.key() == "Enter" && !ev.shift_key() {
                                        ev.prevent_default();
                                        send_message.dispatch(());
                                    }
                                }
                                placeholder="Ask anything about your business... (Shift+Enter for new line)"
                                rows="3"
                                disabled=sending
                            />
                            <button 
                                class="send-btn" 
                                on:click=move |_| send_message.dispatch(())
                                disabled=move || input.get().trim().is_empty() || sending.get()
                            >
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <path d="M22 2L11 13M22 2l-7 20-4-9-9-4 20-7z"/>
                                </svg>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[derive(Clone)]
struct ChatMessage {
    role: String,
    content: String,
    timestamp: chrono::DateTime<chrono::Utc>,
}

#[component]
fn ChatMessageView(message: ChatMessage) -> impl IntoView {
    let is_user = message.role == "user";
    
    view! {
        <div class=format!("message {}", if is_user { "user" } else { "assistant" })>
            <div class="message-avatar">
                {if is_user { "You" } else { "AI" }}
            </div>
            <div class="message-content">
                <div class="message-text">{message.content}</div>
                <div class="message-time">{message.timestamp.format("%H:%M").to_string()}</div>
            </div>
        </div>
    }
}