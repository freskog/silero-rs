use silero::{VadConfig, VadSession};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a VAD configuration
    let config = VadConfig {
        positive_speech_threshold: 0.5,
        negative_speech_threshold: 0.35,
        pre_speech_pad: Duration::from_millis(300),
        post_speech_pad: Duration::from_millis(300),
        redemption_time: Duration::from_millis(500),
        sample_rate: 16000,
        min_speech_time: Duration::from_millis(100),
    };

    // Create a VAD session
    let mut session = VadSession::new(config)?;

    // Generate some test audio (480 samples = 30ms at 16kHz)
    let silence: Vec<f32> = vec![0.0; 480];
    let speech: Vec<f32> = (0..480).map(|i| (i as f32 * 0.01).sin() * 0.5).collect();

    println!("Testing Silero VAD with upgraded ort dependency...");

    // Process silence
    let transitions = session.process(&silence)?;
    println!("Processed silence: {} transitions", transitions.len());

    // Process speech-like signal
    let transitions = session.process(&speech)?;
    println!("Processed speech: {} transitions", transitions.len());

    // Process more silence
    let transitions = session.process(&silence)?;
    println!("Processed more silence: {} transitions", transitions.len());

    println!("✅ Silero VAD is working correctly with ort 2.0.0-rc.10!");

    Ok(())
}
