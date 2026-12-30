//! The same as speakers.rs for a browser, where web/sound.js does the work. What is worked out stays with the thread that plays
//! it, so here there are only names for it.

use mech_sound::music::Theme;
use mech_sound::parcel::Words;
use mech_sound::{Levels, Play};
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{RecvError, TryRecvError};
use wasm_bindgen::prelude::*;

mod page {
    use super::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = ["window", "speakers"], catch)]
        pub fn open() -> Result<(), JsValue>;
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn make(what: i32);
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn has(what: i32) -> i32;
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn play(words: Vec<f32>);
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn set(words: Vec<f32>);
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn score(theme: u32);
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn forget(theme: u32);
        #[wasm_bindgen(js_namespace = ["window", "speakers"])]
        pub fn played() -> f64;
    }
}

/// As the page calls the sounds that play once. Themes go by their number.
const BANK: i32 = -1;

pub struct Bank;

pub struct Suite {
    pub theme: Theme,
}

impl Drop for Suite {
    fn drop(&mut self) {
        page::forget(self.theme as u32);
    }
}

/// Something that is being worked out.
pub struct Making<T> {
    what: i32,
    done: fn(i32) -> T,
}

impl<T> Making<T> {
    fn begin(what: i32, done: fn(i32) -> T) -> Self {
        page::make(what);
        Self { what, done }
    }

    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        match page::has(self.what) {
            1 => Ok((self.done)(self.what)),
            0 => Err(TryRecvError::Empty),
            _ => Err(TryRecvError::Disconnected),
        }
    }

    /// Nothing can be waited for in the page's own thread.
    pub fn recv(&self) -> Result<T, RecvError> {
        self.try_recv().map_err(|_| RecvError)
    }
}

pub fn make_bank() -> Making<Bank> {
    Making::begin(BANK, |_| Bank)
}

pub fn make_suite(theme: Theme) -> Making<Suite> {
    let named = |number: i32| Suite { theme: Theme::read(&[number as f32]).expect("it came from a theme") };
    Making::begin(theme as i32, named)
}

pub struct Speakers;

impl Speakers {
    pub fn tape(_: &Path) -> std::io::Result<Self> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    pub fn next_frame(&mut self, _: bool) {}

    pub fn open() -> Result<Self, String> {
        page::open().map(|()| Self).map_err(|why| format!("{why:?}"))
    }

    /// The one who plays it has it already.
    pub fn fill(&self, _: Arc<Bank>) {}

    pub fn score(&self, suite: Arc<Suite>) {
        page::score(suite.theme as u32);
    }

    pub fn set(&self, levels: Levels) {
        page::set(levels.words());
    }

    pub fn play(&self, play: Play) {
        page::play(play.words());
    }

    pub fn played(&self) -> u64 {
        page::played() as u64
    }
}
