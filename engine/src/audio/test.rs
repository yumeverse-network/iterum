use phonic::{
    DefaultOutputDevice,
    Error,
    FilePlaybackOptions,
    ParameterValueUpdate,
    Player,
    effects::{ChorusEffect, ReverbEffect},
    four_cc::FourCC
};

/*pub fn play() -> Result<(), Error> {
    let (playback_status_sender, playback_status_receiver) = sync_channel(32);
    let mut player = Player::new(DefaultOutputDevice::open()?, Some(playback_status_sender));

    // In memory
    /*let small_file = player.play_file(
        "engine/src/core/assets/audio/untitled.mp3",
        FilePlaybackOptions::default()
    )?;*/

    // Stream
    let long_file = player.play_file(
        "engine/src/core/assets/audio/untitled.mp3",
        FilePlaybackOptions::default()
            .streamed()
            .volume_db(-6.0)
            .speed(1.0)
            .repeat(2)
    )?;

    std::thread::spawn(move || {
        while let Ok(event) = playback_status_receiver.recv() {
            match event {
                PlaybackStatusEvent::Position { id, path, context: _, position } => {
                    println!("Playback pos of source is #{id} 'path': {pos} ",
                        pos = position.as_secs_f32()
                    );
                }
                PlaybackStatusEvent::Stopped { id, path, context: _, exhausted, } => {
                    if exhausted {
                        println!("Playback of #{id} '{path}' finished");
                    } else {
                        println!("Playback of #{id} '{path}' was stopped");
                    }
                }
            }
        }
    });

    //long_file.seek(Duration::from_secs(5), None)?;

    while long_file.is_playing() {
        std::thread::sleep(Duration::from_millis(100));
    }
    
    /*let now = player.output_sample_frame_position();
    let samples_per_second = player.output_sample_rate() as u64;

    if long_file.is_playing() {
        long_file.set_volume(0.3, now + samples_per_second)?; //fade after 1 sec
        long_file.stop(now + 2 * samples_per_second)?; //stop after 2 secs
    }*/

    //player.stop_all_sources()?;
    
    Ok(())
}*/

pub struct AudioEngine {
    player: Player,
}

impl AudioEngine {
    pub fn new() -> Result<Self, Error> {
        let player = Player::new(DefaultOutputDevice::open()?, None);
        Ok(Self { player })
    }

    pub fn play(&mut self, path: &str) -> Result<(), Error> {
        let reverb = self.player.add_effect(ReverbEffect::with_parameters(0.6, 0.9), None)?;
        let chorus_mixer = self.player.add_mixer(None)?;
        let chorus = self.player.add_effect(ChorusEffect::default(), chorus_mixer.id())?;

        reverb.set_parameter(ReverbEffect::ROOM_SIZE.value_update(0.9), None)?;
        chorus.set_parameter((FourCC(*b"rate"), ParameterValueUpdate::Normalized(0.5)), None)?;

        self.player.play_file(
            path,
            FilePlaybackOptions::default()
                .target_mixer(chorus_mixer.id())
                .streamed()
                .volume_db(-6.0)
                .speed(1.0)
                .repeat(10)
        )?;

        Ok(())
    }
}