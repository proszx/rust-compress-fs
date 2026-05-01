//! Image compression strategy using FFmpeg

use crate::storage::compression::strategy::{CompressionStrategy, init_ffmpeg};
use tracing::info;

pub struct ImageCompressionStrategy;

#[async_trait::async_trait]
impl CompressionStrategy for ImageCompressionStrategy {
    async fn compress(&self, input_path: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Compressing image file: {} -> {}", input_path, output_path);
        
        // Initialize FFmpeg
        init_ffmpeg()?;
        
        // Create input context
        let mut ictx = ffmpeg_next::format::input(&input_path)?;
        
        // Create output context
        let mut octx = ffmpeg_next::format::output(&output_path)?;
        
        // Find best video stream
        let input_video_stream = ictx.streams().best(ffmpeg_next::media::Type::Video).ok_or("No video stream found")?;
        let video_stream_index = input_video_stream.index();
        
        // Create decoder
        let mut decoder = ffmpeg_next::decoder::video::Video::new(input_video_stream.codec().decoder().video()?.codec())?;
        decoder.set_parameters(input_video_stream.parameters())?;
        
        // Create encoder
        let encoder_codec = ffmpeg_next::encoder::find(ffmpeg_next::codec::Id::JPEG).ok_or("JPEG encoder not found")?;
        let mut encoder = ffmpeg_next::encoder::video::Video::new(encoder_codec, decoder.width(), decoder.height())?;
        encoder.set_format(decoder.format());
        encoder.set_frame_rate(decoder.frame_rate());
        
        // Add output stream
        let mut ost = octx.add_stream(encoder_codec)?;
        ost.set_parameters(&encoder.codec().parameters());
        
        // Write header
        octx.write_header()?;
        
        // Process frames
        for (stream, packet) in ictx.packets() {
            if stream.index() == video_stream_index {
                // Decode packet
                decoder.decode(&packet, &mut |frame| {
                    // Encode frame with quality setting (similar to -quality 85 in ImageMagick)
                    encoder.set_parameter("qmin", 10)?;  // JPEG quality approximation
                    encoder.set_parameter("qmax", 30)?;  // JPEG quality approximation
                    
                    // Encode frame
                    encoder.encode(frame, &mut |encoded_packet| {
                        let mut opacket = encoded_packet;
                        opacket.set_stream(0);
                        opacket.rescale_ts(decoder.time_base(), ost.time_base());
                        octx.write_interleaved(&mut opacket)?;
                        Ok(())
                    })?;
                    Ok(())
                })?;
            }
        }
        
        // Flush encoder
        encoder.flush(&mut |encoded_packet| {
            let mut opacket = encoded_packet;
            opacket.set_stream(0);
            opacket.rescale_ts(decoder.time_base(), ost.time_base());
            octx.write_interleaved(&mut opacket)?;
            Ok(())
        })?;
        
        // Write trailer
        octx.write_trailer()?;
        
        info!("Image compression successful: {} -> {}", input_path, output_path);
        Ok(())
    }
}