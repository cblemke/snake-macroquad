//! La música y los efectos escuchan los eventos de la partida; no cambian sus reglas.

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound, load_sound_from_bytes, play_sound, stop_sound,
};

pub struct Audio {
    music: Option<Sound>,
    pickup: Option<Sound>,
    crash: Option<Sound>,
    muted: bool,
}

impl Audio {
    pub async fn load() -> Self {
        let audio = Self {
            // La pista de fondo es opcional; una copia limpia conserva los efectos.
            music: load_sound("src/sound/snake-arcade.ogg").await.ok(),
            pickup: load_sound_from_bytes(include_bytes!("sound/pickup.wav"))
                .await
                .ok(),
            crash: load_sound_from_bytes(include_bytes!("sound/crash.wav"))
                .await
                .ok(),
            muted: false,
        };
        audio.play(&audio.music, 0.21, true);
        audio
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            for sound in [&self.music, &self.pickup, &self.crash]
                .into_iter()
                .flatten()
            {
                stop_sound(sound);
            }
        } else {
            self.play(&self.music, 0.21, true);
        }
    }

    pub fn pickup(&self) {
        self.play(&self.pickup, 0.53, false);
    }

    pub fn crash(&self) {
        self.play(&self.crash, 0.55, false);
    }

    fn play(&self, sound: &Option<Sound>, volume: f32, looped: bool) {
        if let Some(sound) = sound.as_ref().filter(|_| !self.muted) {
            play_sound(sound, PlaySoundParams { looped, volume });
        }
    }
}
