use bytes::BytesMut;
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

        Ok(())
    }

    pub async fn stop_recording(
        &mut self,
        _tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult> {
        if !self.is_recording {
            return Err(CoreError::Internal("Not recording".into()));
        }

        self.is_recording = false;

        Ok(TranscriptionResult {
            text: String::new(),
            language: "en".to_string(),
            duration: 0.0,
            segments: vec![],
            confidence: None,
        })
    }

    pub async fn transcribe_file(
        &self,
        file_path: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult> {
        let audio_data = tokio::fs::read(file_path)
            .await
            .map_err(|e| CoreError::Io(e))?;

        let result = self
            .voice_provider
            .transcribe(
                &audio_data,
                AudioFormat::Wav,
                &TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string()),
            )
            .await?;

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
