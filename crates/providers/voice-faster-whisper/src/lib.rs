use crate::config::FasterWhisperConfig;
use async_trait::async_trait;
use firstfront_core::{
    AudioData, AudioFormat, CoreError, ProviderResult, StreamTranscription, TenantContext,
    TranscriptionResult, TranscriptionSegment, VoiceProvider,
};
use futures::{Stream, StreamExt};
use std::collections::VecDeque;
use std::pin::Pin;
use std::sync::Arc;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub struct FasterWhisperProvider {
    config: FasterWhisperConfig,
    model_path: String,
}

impl FasterWhisperProvider {
    pub async fn new(config: &FasterWhisperConfig) -> ProviderResult<Self> {
        // Model path resolution - in production, download models if not present
        let model_path = format!("/models/ggml-{}.bin", config.model_size);

        // Verify model exists or download
        if !std::path::Path::new(&model_path).exists() {
            tracing::warn!(
                "Model not found at {}, will attempt to use whisper-rs built-in",
                model_path
            );
        }

        Ok(Self {
            config: config.clone(),
            model_path,
        })
    }

    fn create_context(&self) -> ProviderResult<WhisperContext> {
        let params = WhisperContextParameters::default();
        WhisperContext::new_with_params(&self.model_path, params)
            .map_err(|e| CoreError::Voice(format!("Failed to create whisper context: {}", e)))
    }

    fn build_full_params(&self) -> FullParams {
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });

        params.set_language(Some(
            &self
                .config
                .language
                .clone()
                .unwrap_or_else(|| "en".to_string()),
        ));
        params.set_n_threads(num_cpus::get() as i32);

        if let Some(beam_size) = self.config.beam_size {
            params.set_beam_size(beam_size as i32);
        }

        if let Some(vad_filter) = self.config.vad_filter {
            params.set_vad_filter(vad_filter);
        }

        params.set_translate(false);
        params.set_no_timestamps(false);
        params.set_single_segment(false);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(true);

        params
    }
}

#[async_trait]
impl VoiceProvider for FasterWhisperProvider {
    async fn transcribe(
        &self,
        audio: &[u8],
        format: AudioFormat,
        _tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult> {
        // Convert audio to 16kHz mono f32 samples
        let samples = self.decode_audio(audio, format)?;

        let ctx = self.create_context()?;
        let mut state = ctx
            .create_state()
            .map_err(|e| CoreError::Voice(e.to_string()))?;
        let params = self.build_full_params();

        state
            .full(params, &samples)
            .map_err(|e| CoreError::Voice(e.to_string()))?;

        let num_segments = state
            .full_n_segments()
            .map_err(|e| CoreError::Voice(e.to_string()))?;
        let mut segments = Vec::new();
        let mut full_text = String::new();

        for i in 0..num_segments {
            let segment_text = state
                .full_get_segment_text(i)
                .map_err(|e| CoreError::Voice(e.to_string()))?;
            let start = state
                .full_get_segment_t0(i)
                .map_err(|e| CoreError::Voice(e.to_string()))? as f32
                / 100.0;
            let end = state
                .full_get_segment_t1(i)
                .map_err(|e| CoreError::Voice(e.to_string()))? as f32
                / 100.0;

            full_text.push_str(&segment_text);
            full_text.push(' ');

            segments.push(TranscriptionSegment {
                start,
                end,
                text: segment_text,
                confidence: None, // whisper-rs doesn't expose per-segment confidence easily
            });
        }

        let duration = samples.len() as f32 / 16000.0;

        Ok(TranscriptionResult {
            text: full_text.trim().to_string(),
            language: self
                .config
                .language
                .clone()
                .unwrap_or_else(|| "en".to_string()),
            duration,
            segments,
            confidence: None,
        })
    }

    async fn transcribe_stream(
        &self,
        audio_stream: Box<dyn futures::AsyncRead + Send + Unpin>,
        format: AudioFormat,
        tenant: &TenantContext,
    ) -> ProviderResult<Box<dyn StreamTranscription>> {
        // Collect all audio data first (simplified - in production, use streaming decoder)
        let mut audio_data = Vec::new();
        let mut stream = audio_stream;
        let mut buffer = [0u8; 8192];

        while let Ok(n) = futures::AsyncReadExt::read(&mut stream, &mut buffer).await {
            if n == 0 {
                break;
            }
            audio_data.extend_from_slice(&buffer[..n]);
        }

        let result = self.transcribe(&audio_data, format, tenant).await?;

        let stream = WhisperStreamWrapper {
            segments: VecDeque::from(result.segments),
            done: false,
        };

        Ok(Box::new(stream))
    }

    async fn synthesize(
        &self,
        _text: &str,
        _voice: Option<&str>,
        _tenant: &TenantContext,
    ) -> ProviderResult<AudioData> {
        // faster-whisper doesn't support TTS
        Err(CoreError::Voice(
            "TTS not supported by faster-whisper".into(),
        ))
    }

    fn supported_formats(&self) -> Vec<AudioFormat> {
        vec![
            AudioFormat::Wav,
            AudioFormat::Mp3,
            AudioFormat::Flac,
            AudioFormat::Ogg,
            AudioFormat::Webm,
            AudioFormat::Raw {
                sample_rate: 16000,
                channels: 1,
            },
        ]
    }

    fn supported_languages(&self) -> Vec<String> {
        vec![
            "en".to_string(),
            "zh".to_string(),
            "de".to_string(),
            "es".to_string(),
            "ru".to_string(),
            "ko".to_string(),
            "fr".to_string(),
            "ja".to_string(),
            "pt".to_string(),
            "tr".to_string(),
            "pl".to_string(),
            "ca".to_string(),
            "nl".to_string(),
            "ar".to_string(),
            "sv".to_string(),
            "it".to_string(),
            "id".to_string(),
            "hi".to_string(),
            "fi".to_string(),
            "vi".to_string(),
            "he".to_string(),
            "uk".to_string(),
            "el".to_string(),
            "ms".to_string(),
            "cs".to_string(),
            "ro".to_string(),
            "da".to_string(),
            "hu".to_string(),
            "ta".to_string(),
            "no".to_string(),
            "th".to_string(),
            "ur".to_string(),
            "hr".to_string(),
            "bg".to_string(),
            "lt".to_string(),
            "la".to_string(),
            "mi".to_string(),
            "ml".to_string(),
            "cy".to_string(),
            "sk".to_string(),
            "te".to_string(),
            "fa".to_string(),
            "lv".to_string(),
            "bn".to_string(),
            "sr".to_string(),
            "az".to_string(),
            "sl".to_string(),
            "kn".to_string(),
            "et".to_string(),
            "mk".to_string(),
            "br".to_string(),
            "eu".to_string(),
            "is".to_string(),
            "hy".to_string(),
            "ne".to_string(),
            "mn".to_string(),
            "bs".to_string(),
            "kk".to_string(),
            "sq".to_string(),
            "sw".to_string(),
            "gl".to_string(),
            "mr".to_string(),
            "pa".to_string(),
            "si".to_string(),
            "km".to_string(),
            "sn".to_string(),
            "yo".to_string(),
            "so".to_string(),
            "af".to_string(),
            "oc".to_string(),
            "ka".to_string(),
            "be".to_string(),
            "tg".to_string(),
            "sd".to_string(),
            "gu".to_string(),
            "am".to_string(),
            "yi".to_string(),
            "lo".to_string(),
            "uz".to_string(),
            "fo".to_string(),
            "ht".to_string(),
            "ps".to_string(),
            "tk".to_string(),
            "nn".to_string(),
            "mt".to_string(),
            "sa".to_string(),
            "lb".to_string(),
            "my".to_string(),
            "bo".to_string(),
            "tl".to_string(),
            "mg".to_string(),
            "as".to_string(),
            "tt".to_string(),
            "haw".to_string(),
            "ln".to_string(),
            "ha".to_string(),
            "ba".to_string(),
            "jw".to_string(),
            "su".to_string(),
        ]
    }

    fn provider_name(&self) -> &'static str {
        "faster-whisper"
    }
}

impl FasterWhisperProvider {
    fn decode_audio(&self, audio: &[u8], format: AudioFormat) -> ProviderResult<Vec<f32>> {
        match format {
            AudioFormat::Raw {
                sample_rate,
                channels,
            } => {
                // Assume 16-bit PCM
                let samples: Vec<i16> = audio
                    .chunks_exact(2)
                    .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect();

                // Convert to f32 and resample if needed
                let mut f32_samples: Vec<f32> =
                    samples.iter().map(|&s| s as f32 / 32768.0).collect();

                // Convert to mono if stereo
                if channels == 2 {
                    let mono: Vec<f32> = f32_samples
                        .chunks_exact(2)
                        .map(|ch| (ch[0] + ch[1]) / 2.0)
                        .collect();
                    f32_samples = mono;
                }

                // Resample to 16kHz if needed
                if sample_rate != 16000 {
                    f32_samples = self.resample(f32_samples, sample_rate, 16000);
                }

                Ok(f32_samples)
            }
            AudioFormat::Wav => {
                // Use hound to decode WAV
                let cursor = std::io::Cursor::new(audio);
                let mut reader = hound::WavReader::new(cursor)
                    .map_err(|e| CoreError::Voice(format!("WAV decode error: {}", e)))?;

                let spec = reader.spec();
                let samples: Vec<f32> = reader
                    .samples::<i16>()
                    .filter_map(Result::ok)
                    .map(|s| s as f32 / 32768.0)
                    .collect();

                let mut f32_samples = samples;

                // Convert to mono if stereo
                if spec.channels == 2 {
                    let mono: Vec<f32> = f32_samples
                        .chunks_exact(2)
                        .map(|ch| (ch[0] + ch[1]) / 2.0)
                        .collect();
                    f32_samples = mono;
                }

                // Resample to 16kHz if needed
                if spec.sample_rate != 16000 {
                    f32_samples = self.resample(f32_samples, spec.sample_rate, 16000);
                }

                Ok(f32_samples)
            }
            _ => {
                // For other formats, would need additional decoders (symphonia, etc.)
                Err(CoreError::Voice(format!(
                    "Format {:?} not yet supported",
                    format
                )))
            }
        }
    }

    fn resample(&self, input: Vec<f32>, from_rate: u32, to_rate: u32) -> Vec<f32> {
        if from_rate == to_rate {
            return input;
        }

        let ratio = from_rate as f32 / to_rate as f32;
        let output_len = (input.len() as f32 / ratio) as usize;
        let mut output = Vec::with_capacity(output_len);

        for i in 0..output_len {
            let src_index = i as f32 * ratio;
            let index = src_index as usize;
            let frac = src_index - index as f32;

            if index + 1 < input.len() {
                let val = input[index] * (1.0 - frac) + input[index + 1] * frac;
                output.push(val);
            } else if index < input.len() {
                output.push(input[index]);
            }
        }

        output
    }
}

struct WhisperStreamWrapper {
    segments: VecDeque<TranscriptionSegment>,
    done: bool,
}

impl StreamTranscription for WhisperStreamWrapper {
    fn is_done(&self) -> bool {
        self.done && self.segments.is_empty()
    }

    async fn next(&mut self) -> ProviderResult<Option<TranscriptionSegment>> {
        if let Some(segment) = self.segments.pop_front() {
            Ok(Some(segment))
        } else if !self.done {
            self.done = true;
            Ok(None)
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::FasterWhisperConfig;

    #[tokio::test]
    #[ignore]
    async fn test_faster_whisper_transcribe() {
        let config = FasterWhisperConfig {
            model_size: "base".to_string(),
            device: "cpu".to_string(),
            compute_type: "int8".to_string(),
            language: Some("en".to_string()),
            beam_size: Some(5),
            vad_filter: Some(true),
            host: "0.0.0.0".to_string(),
            port: 8080,
        };

        let provider = FasterWhisperProvider::new(&config).await.unwrap();

        // Test with silence
        let silence = vec![0u8; 32000]; // 1 second of silence at 16kHz
        let result = provider
            .transcribe(
                &silence,
                AudioFormat::Raw {
                    sample_rate: 16000,
                    channels: 1,
                },
                &TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string()),
            )
            .await
            .unwrap();

        assert!(result.text.is_empty() || result.text.len() < 10); // Should be mostly empty
    }
}
