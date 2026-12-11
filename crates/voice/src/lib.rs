use bytes::BytesMut;
use cpal::{Channels, SampleFormat, SampleRate, Stream, StreamConfig};
use firstfront_brain::BusinessBrain;
use firstfront_core::{
    AudioFormat, CoreError, ProviderResult, TenantContext, TranscriptionResult, VoiceProvider,
};
use firstfront_voice_faster_whisper::FasterWhisperProvider;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

pub struct VoiceCapture {
    voice_provider: Arc<FasterWhisperProvider>,
    brain: Arc<BusinessBrain>,
    audio_sender: Option<mpsc::Sender<AudioChunk>>,
    audio_receiver: Option<mpsc::Receiver<AudioChunk>>,
    is_recording: bool,
    sample_rate: u32,
    channels: u16,
    buffer: BytesMut,
}

#[derive(Debug, Clone)]
pub struct AudioChunk {
    pub data: Vec<u8>,
    pub timestamp: std::time::Instant,
    pub format: AudioFormat,
}

impl VoiceCapture {
    pub async fn new(
        voice_provider: Arc<FasterWhisperProvider>,
        brain: Arc<BusinessBrain>,
    ) -> ProviderResult<Self> {
        let (tx, rx) = mpsc::channel(100);

        Ok(Self {
            voice_provider,
            brain,
            audio_sender: Some(tx),
            audio_receiver: Some(rx),
            is_recording: false,
            sample_rate: 16000,
            channels: 1,
            buffer: BytesMut::new(),
        })
    }

    pub async fn start_hotkey_listener(&mut self) -> ProviderResult<()> {
        // In production, use global hotkey (e.g., Super+V)
        // This is a simplified version using a channel
        tracing::info!("Voice capture hotkey listener started (placeholder)");
        Ok(())
    }

    pub async fn start_recording(&mut self) -> ProviderResult<()> {
        if self.is_recording {
            return Err(CoreError::Internal("Already recording".into()));
        }

        self.is_recording = true;
        self.buffer.clear();

        // Start audio input stream
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| CoreError::Voice("No input device found".into()))?;

        let config = StreamConfig {
            channels: self.channels,
            sample_rate: SampleRate(self.sample_rate),
            buffer_size: cpal::BufferSize::Default,
        };

        let sender = self.audio_sender.as_ref().unwrap().clone();

        let err_fn = move |err| {
            tracing::error!("Audio stream error: {}", err);
        };

        let stream = device
            .build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    // Convert f32 samples to bytes (16-bit PCM)
                    let mut bytes = Vec::with_capacity(data.len() * 2);
                    for &sample in data {
                        let s = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
                        bytes.extend_from_slice(&s.to_le_bytes());
                    }

                    let chunk = AudioChunk {
                        data: bytes,
                        timestamp: std::time::Instant::now(),
                        format: AudioFormat::Raw {
                            sample_rate: 16000,
                            channels: 1,
                        },
                    };

                    let _ = sender.try_send(chunk);
                },
                err_fn,
                None,
            )
            .map_err(|e| CoreError::Voice(format!("Failed to build audio stream: {}", e)))?;

        stream
            .play()
            .map_err(|e| CoreError::Voice(format!("Failed to start audio stream: {}", e)))?;

        // Store stream (in production, keep it alive)
        // self.stream = Some(stream);

        tracing::info!("Recording started");
        Ok(())
    }

    pub async fn stop_recording(
        &mut self,
        tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult> {
        if !self.is_recording {
            return Err(CoreError::Internal("Not recording".into()));
        }

        self.is_recording = false;

        // Collect all audio chunks
        let mut audio_data = Vec::new();
        if let Some(rx) = &mut self.audio_receiver {
            while let Ok(chunk) = rx.try_recv() {
                audio_data.extend_from_slice(&chunk.data);
            }
        }

        if audio_data.is_empty() {
            return Ok(TranscriptionResult {
                text: String::new(),
                language: "en".to_string(),
                duration: 0.0,
                segments: vec![],
                confidence: None,
            });
        }

        // Transcribe
        let result = self
            .voice_provider
            .transcribe(
                &audio_data,
                AudioFormat::Raw {
                    sample_rate: 16000,
                    channels: 1,
                },
                tenant,
            )
            .await?;

        // Add to brain inbox
        if !result.text.trim().is_empty() {
            self.brain
                .add_voice_brief(tenant, result.text.clone())
                .await?;
        }

        tracing::info!(
            "Recording stopped, transcribed: {} chars",
            result.text.len()
        );
        Ok(result)
    }

    pub async fn transcribe_file(
        &self,
        file_path: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult> {
        let audio_data = tokio::fs::read(file_path)
            .await
            .map_err(|e| CoreError::Io(e))?;

        let result = self
            .voice_provider
            .transcribe(
                &audio_data,
                AudioFormat::Wav, // Assume WAV for files
                tenant,
            )
            .await?;

        if !result.text.trim().is_empty() {
            self.brain
                .add_voice_brief(tenant, result.text.clone())
                .await?;
        }

        Ok(result)
    }
}

pub struct VoiceService {
    capture: VoiceCapture,
    tenant_context: TenantContext,
}

impl VoiceService {
    pub async fn new(
        voice_provider: Arc<FasterWhisperProvider>,
        brain: Arc<BusinessBrain>,
        tenant_context: TenantContext,
    ) -> ProviderResult<Self> {
        let capture = VoiceCapture::new(voice_provider, brain).await?;
        Ok(Self {
            capture,
            tenant_context,
        })
    }

    pub async fn toggle_recording(&mut self) -> ProviderResult<Option<TranscriptionResult>> {
        if self.capture.is_recording {
            let result = self.capture.stop_recording(&self.tenant_context).await?;
            Ok(Some(result))
        } else {
            self.capture.start_recording().await?;
            Ok(None)
        }
    }

    pub async fn process_audio_file(&self, path: &str) -> ProviderResult<TranscriptionResult> {
        self.capture
            .transcribe_file(path, &self.tenant_context)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firstfront_brain::BusinessBrain;
    use firstfront_core::TenantContext;
    use firstfront_voice_faster_whisper::FasterWhisperProvider;

    #[tokio::test]
    #[ignore]
    async fn test_voice_capture() {
        let voice_provider = Arc::new(
            FasterWhisperProvider::new(&Default::default())
                .await
                .unwrap(),
        );
        let brain = Arc::new(
            BusinessBrain::new(
                Arc::new(
                    firstfront_vector_pgvector::PgVectorProvider::new(&Default::default())
                        .await
                        .unwrap(),
                ),
                Arc::new(
                    firstfront_git_gitea::GiteaProvider::new(&Default::default())
                        .await
                        .unwrap(),
                ),
                std::path::PathBuf::from("/tmp/test-brain"),
            )
            .await
            .unwrap(),
        );

        let tenant = TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string());
        let mut capture = VoiceCapture::new(voice_provider, brain).await.unwrap();

        capture.start_recording().await.unwrap();
        // Simulate recording
        tokio::time::sleep(Duration::from_secs(2)).await;
        let result = capture.stop_recording(&tenant).await.unwrap();

        assert!(result.duration > 0.0);
    }
}
