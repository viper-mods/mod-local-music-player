#![no_std]

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

use viper::controls::{self, Control};
use viper::{Args, Error, Game, Key, Mod, Result};

viper::register!(register);

const CMD_FILE: &str = "cmd.txt";
const STATE_FILE: &str = "state.txt";

const POLL_MS: u64 = 200;

// Game control for controller button (INPUT_CONTEXT = usually a face button)
const CTRL_PLAY_PAUSE: Control = Control::named("INPUT_CONTEXT");

static mut CMD_SEQ: u64 = 0;

fn send_cmd(g: &Game<'_>, cmd: &str) {
    unsafe {
        CMD_SEQ = CMD_SEQ.wrapping_add(1).max(1);
        let body = format!("seq={}\ncmd={}\n", CMD_SEQ, cmd);
        let _ = g.write_mod_file(CMD_FILE, body.as_bytes());
        viper::log!("local-music: sent cmd #{}: {}", CMD_SEQ, cmd);
    }
}

fn read_state(g: &Game<'_>) -> (String, bool) {
    let Ok(text) = g.read_mod_text(STATE_FILE) else {
        return (String::new(), false);
    };
    let mut track = String::new();
    let mut playing = false;
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "track" => track = v.trim().to_string(),
                "playing" => playing = matches!(v.trim(), "1" | "true" | "yes"),
                _ => {}
            }
        }
    }
    (track, playing)
}

struct Shared {
    last_track: String,
    // Controller state tracking
    ctrl_was_pressed: bool,
}

fn register(m: &mut Mod) {
    m.author("VIper").description("Local music player - plays MP3s from a music folder. Use controller INPUT_CONTEXT button or keyboard.");

    let shared = Rc::new(RefCell::new(Shared {
        last_track: String::new(),
        ctrl_was_pressed: false,
    }));

    // Keyboard hotkeys (still work)
    {
        let s = shared.clone();
        // VIper has no main-keyboard "/" key (VK_OEM_2) yet; numpad "/" is the default, rebindable in Key Bindings.
        m.action("music_play_pause", Key::NumpadDivide, move |g| {
            let (track, playing) = read_state(g);
            if playing {
                send_cmd(g, "pause");
                viper::log!("Music paused (keyboard)");
            } else {
                send_cmd(g, "play");
                viper::log!("Music playing (keyboard)");
            }
            let (new_track, _) = read_state(g);
            if !new_track.is_empty() {
                let mut st = s.borrow_mut();
                if new_track != st.last_track {
                    st.last_track = new_track.clone();
                    let _ = g.notify(&format!("Now Playing: {}", new_track));
                }
            }
            Ok(())
        });
    }

    m.action("music_next", Key::Right, move |g| {
        send_cmd(g, "next");
        viper::log!("Music: next track");
        Ok(())
    });

    m.action("music_prev", Key::Left, move |g| {
        send_cmd(g, "prev");
        viper::log!("Music: previous track");
        Ok(())
    });

    m.action("music_stop", Key::Down, move |g| {
        send_cmd(g, "stop");
        viper::log!("Music stopped");
        Ok(())
    });

    // Poll for controller button presses AND track changes
    {
        let s = shared.clone();
        m.on_start(move |g| {
            let s_poll = s.clone();
            g.every(POLL_MS, move |g| {
                // Check controller button (INPUT_CONTEXT)
                let pressed = controls::pressed(g, CTRL_PLAY_PAUSE);
                {
                    let mut st = s_poll.borrow_mut();
                    if pressed && !st.ctrl_was_pressed {
                        // Button just pressed - trigger play/pause
                        let (_, playing) = read_state(g);
                        if playing {
                            send_cmd(g, "pause");
                            viper::log!("Music paused (controller)");
                        } else {
                            send_cmd(g, "play");
                            viper::log!("Music playing (controller)");
                        }
                    }
                    st.ctrl_was_pressed = pressed;
                }

                // Check for track changes
                let (track, _) = read_state(g);
                if !track.is_empty() {
                    let mut st = s_poll.borrow_mut();
                    if track != st.last_track {
                        st.last_track = track.clone();
                        let _ = g.notify(&format!("Now Playing: {}", track));
                        viper::log!("Now Playing: {}", track);
                    }
                }
                Ok(viper::Flow::Continue)
            });
            send_cmd(g, "sync");
            viper::log!("Local music: started (keyboard: /, controller: INPUT_CONTEXT button)");
            Ok(())
        });
    }
}
