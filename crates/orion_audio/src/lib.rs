use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AudioChannel {
    Master,
    Music,
    Sfx,
    Ui,
    Ambience,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum AudioCommand {
    Play {
        path: PathBuf,
        channel: AudioChannel,
        looping: bool,
    },
    StopChannel(AudioChannel),
    SetVolume {
        channel: AudioChannel,
        volume: f32,
    },
    Pause,
    Resume,
}

#[derive(Clone, Debug)]
pub struct AudioSystem {
    volumes: HashMap<AudioChannel, f32>,
    queued_commands: Vec<AudioCommand>,
    paused: bool,
}

impl Default for AudioSystem {
    fn default() -> Self {
        let mut volumes = HashMap::new();
        for channel in [
            AudioChannel::Master,
            AudioChannel::Music,
            AudioChannel::Sfx,
            AudioChannel::Ui,
            AudioChannel::Ambience,
        ] {
            volumes.insert(channel, 1.0);
        }

        Self {
            volumes,
            queued_commands: Vec::new(),
            paused: false,
        }
    }
}

impl AudioSystem {
    pub fn queue(&mut self, command: AudioCommand) {
        match command {
            AudioCommand::SetVolume { channel, volume } => {
                self.set_volume(channel, volume);
            }
            AudioCommand::Pause => {
                self.paused = true;
            }
            AudioCommand::Resume => {
                self.paused = false;
            }
            _ => {}
        }

        self.queued_commands.push(command);
    }

    pub fn set_volume(&mut self, channel: AudioChannel, volume: f32) {
        self.volumes.insert(channel, volume.clamp(0.0, 1.0));
    }

    pub fn volume(&self, channel: AudioChannel) -> f32 {
        self.volumes.get(&channel).copied().unwrap_or(1.0)
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn drain_commands(&mut self) -> impl Iterator<Item = AudioCommand> + '_ {
        self.queued_commands.drain(..)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_channel_volume() {
        let mut audio = AudioSystem::default();
        audio.set_volume(AudioChannel::Music, 2.0);

        assert_eq!(audio.volume(AudioChannel::Music), 1.0);
    }

    #[test]
    fn queues_commands_for_backend() {
        let mut audio = AudioSystem::default();
        audio.queue(AudioCommand::Pause);

        assert!(audio.is_paused());
        assert_eq!(audio.drain_commands().count(), 1);
    }
}
