#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::{
    AudioData, AudioFormat, CoreError, ProviderResult, StreamTranscription, TenantContext,
    TranscriptionResult, TranscriptionSegment, VoiceProvider,
};
use futures::StreamExt;
use std::collections::VecDeque;
use std::pin::Pin;

pub struct FasterWhisperProvider {
    config: firstfront_core::config::FasterWhisperConfig,
}

impl FasterWhisperProvider {
    pub async fn new(
        config: &firstfront_core::config::FasterWhisperConfig,
    ) -> ProviderResult<Self> {
        Ok(Self {
            config: config.clone(),
        })
    }
}

#[async_trait]
impl VoiceProvider for FasterWhisperProvider {
    async fn transcribe(
        &self,
        _audio: &[u8],
        _format: AudioFormat,
        _tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult> {
        Ok(TranscriptionResult {
            text: String::new(),
            language: "en".to_string(),
            duration: 0.0,
            segments: vec![],
            confidence: None,
        })
    }

    async fn transcribe_stream(
        &self,
        _audio_stream: Box<dyn futures::io::AsyncRead + Send + Unpin>,
        _format: AudioFormat,
        _tenant: &TenantContext,
    ) -> ProviderResult<Box<dyn StreamTranscription>> {
        Ok(Box::new(EmptyStream))
    }

    async fn synthesize(
        &self,
        _text: &str,
        _voice: Option<&str>,
        _tenant: &TenantContext,
    ) -> ProviderResult<AudioData> {
        Err(CoreError::Voice("TTS not supported".into()))
    }

    fn supported_formats(&self) -> Vec<AudioFormat> {
        vec![
            AudioFormat::Wav,
            AudioFormat::Raw {
                sample_rate: 16000,
                channels: 1,
            },
        ]
    }

    fn supported_languages(&self) -> Vec<String> {
        vec!["en".to_string()]
    }

    fn provider_name(&self) -> &'static str {
        "faster-whisper"
    }
}

struct EmptyStream;

impl StreamTranscription for EmptyStream {
    fn next(&mut self) -> ProviderResult<Option<TranscriptionSegment>> {
        Ok(None)
    }

    fn is_done(&self) -> bool {
        true
    }
}
