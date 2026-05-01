//! Video compression strategy using FFmpeg

use crate::storage::compression::strategy::{CompressionStrategy, init_ffmpeg};
use tracing::info;

pub struct VideoCompressionStrategy;

#[async_trait::async_trait]
impl CompressionStrategy for VideoCompressionStrategy {
    async fn compress(&self, input_path: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Compressing video file: {} -> {}", input_path, output_path);
        
        // Initialize FFmpeg
        init_ffmpeg()?;
        
        // Create a mutable context for input
        let mut ictx = ffmpeg_next::format::input(&input_path)?;
        
        // Create output context
        let mut octx = ffmpeg_next::format::output(&output_path)?;
        
        // Stream mapping
        let mut stream_mapping: Vec<isize> = vec![0; ictx.nb_streams() as usize];
        let mut ost_index = 0;
        
        // Process streams
        for (ist_index, stream) in ictx.streams().enumerate() {
            let ist = ictx.stream(ist_index).ok_or("Unable to get input stream")?;
            let codec = ffmpeg_next::decoder::find(ist.parameters().id()).ok_or("Codec not found")?;
            
            if codec.medium() == ffmpeg_next::media::Type::Video {
                stream_mapping[ist_index] = ost_index as isize;
                ost_index += 1;
                
                // Create output stream
                let mut ost = octx.add_stream(codec)?;
                let mut encoder = ffmpeg_next::encoder::video::Video::new(
                    codec,
                    ist.parameters().width(),
                    ist.parameters().height(),
                )?;
                
                // Set encoder parameters
                encoder.set_time_base(ist.time_base());
                encoder.set_format(ist.parameters().format().video());
                
                // Apply compression parameters
                encoder.set_bit_rate(ist.parameters().bit_rate() / 2); // Reduce bitrate by half
                encoder.set_max_bit_rate(ist.parameters().max_bit_rate() / 2);
                
                // Copy codec parameters to output stream
                ost.set_parameters(&encoder.codec().parameters());
            } else {
                stream_mapping[ist_index] = -1;
            }
        }
        
        // Write output header
        octx.write_header()?;
        
        // Process frames
        for (stream, packet) in ictx.packets() {
            let ist_index = stream.index();
            if stream_mapping[ist_index] < 0 {
                continue;
            }
            
            let ost_index = stream_mapping[ist_index] as usize;
            let ost = octx.stream(ost_index).ok_or("Unable to get output stream")?;
            
            // Rescale timestamps
            let mut packet = packet;
            packet.rescale_ts(stream.time_base(), ost.time_base());
            packet.set_stream(ost_index);
            packet.set_position(-1);
            
            // Write packet
            octx.write_interleaved(&mut packet)?;
        }
        
        // Write trailer
        octx.write_trailer()?;
        
        info!("Video compression successful: {} -> {}", input_path, output_path);
        Ok(())
    }
}