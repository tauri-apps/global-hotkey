// Copyright 2022-2022 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

//! HotKeys describe keyboard global shortcuts.
//!
//! [`HotKey`s](crate::hotkey::HotKey) are used to define a keyboard shortcut consisting
//! of an optional combination of modifier keys (provided by [`Modifiers`](crate::hotkey::Modifiers)) and
//! one key ([`Code`](crate::hotkey::Code)).
//!
//! # Examples
//! They can be created directly
//! ```no_run
//! # use global_hotkey::hotkey::{HotKey, Modifiers, Code};
//! let hotkey = HotKey::new(Some(Modifiers::SHIFT), Code::KeyQ);
//! let hotkey_without_mods = HotKey::new(None, Code::KeyQ);
//! ```
//! or from `&str`, note that all modifiers
//! have to be listed before the non-modifier key, `shift+alt+KeyQ` is legal,
//! whereas `shift+q+alt` is not.
//! ```no_run
//! # use global_hotkey::hotkey::{HotKey};
//! let hotkey: HotKey = "shift+alt+KeyQ".parse().unwrap();
//! # // This assert exists to ensure a test breaks once the
//! # // statement above about ordering is no longer valid.
//! # assert!("shift+KeyQ+alt".parse::<HotKey>().is_err());
//! ```
//!

pub use keyboard_types::{Code, Modifiers};
use std::{borrow::Borrow, fmt::Display, hash::Hash, str::FromStr};

#[cfg(target_os = "macos")]
pub const CMD_OR_CTRL: Modifiers = Modifiers::META;
#[cfg(not(target_os = "macos"))]
pub const CMD_OR_CTRL: Modifiers = Modifiers::CONTROL;

#[derive(thiserror::Error, Debug)]
pub enum HotKeyParseError {
    #[error("Couldn't recognize \"{0}\" as a valid key for hotkey, if you feel like it should be, please report this to https://github.com/tauri-apps/global-hotkey/issues")]
    UnsupportedKey(String),
    #[error("Found empty token while parsing hotkey: {0}")]
    EmptyToken(String),
    #[error("Invalid hotkey format: \"{0}\", an hotkey should have the modifiers first and only one main key, for example: \"Shift + Alt + K\"")]
    InvalidFormat(String),
}

/// A keyboard shortcut that consists of an optional combination
/// of modifier keys (provided by [`Modifiers`](crate::hotkey::Modifiers)) and
/// one key ([`Code`](crate::hotkey::Code)).
#[derive(Debug, Clone, Copy)]
pub struct HotKey {
    /// The hotkey modifiers.
    pub mods: Modifiers,
    /// The hotkey key.
    pub key: Code,
    /// Whether holding this hotkey repeats pressed events. Defaults to false.
    /// This setting does not affect equality or hashing.
    pub repeat: bool,
    /// The hotkey id.
    pub id: u32,
}

impl PartialEq for HotKey {
    fn eq(&self, other: &Self) -> bool {
        self.mods == other.mods && self.key == other.key && self.id == other.id
    }
}

impl Eq for HotKey {}

impl Hash for HotKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.mods.hash(state);
        self.key.hash(state);
        self.id.hash(state);
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for HotKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let hotkey = String::deserialize(deserializer)?;
        hotkey
            .parse()
            .map_err(|e: HotKeyParseError| serde::de::Error::custom(e.to_string()))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for HotKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_string().serialize(serializer)
    }
}

impl HotKey {
    /// Creates a new hotkey to define keyboard shortcuts throughout your application.
    /// Only [`Modifiers::ALT`], [`Modifiers::SHIFT`], [`Modifiers::CONTROL`], and [`Modifiers::META`]
    pub fn new(mods: Option<Modifiers>, key: Code) -> Self {
        Self::new_with_repeat(mods, key, false)
    }

    /// Creates a hotkey that optionally repeats pressed events while held.
    /// A hold ends with a single released event. Windows and X11 use native
    /// repeats; macOS uses the system repeat delay and interval.
    ///
    /// ```
    /// use global_hotkey::hotkey::{HotKey, Code};
    /// let hotkey = HotKey::new_with_repeat(None, Code::KeyA, true);
    /// ```
    pub fn new_with_repeat(mods: Option<Modifiers>, key: Code, repeat: bool) -> Self {
        let mut mods = mods.unwrap_or_else(Modifiers::empty);

        #[allow(deprecated)]
        if mods.contains(Modifiers::SUPER) {
            mods.remove(Modifiers::SUPER);
            mods.insert(Modifiers::META);
        }

        Self {
            mods,
            key,
            repeat,
            id: (mods.bits() << 16) | key as u32,
        }
    }

    /// Returns the id associated with this hotKey
    /// which is a hash of the string represention of modifiers and key within this hotKey.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Returns `true` if this [`Code`] and [`Modifiers`] matches this hotkey.
    pub fn matches(&self, modifiers: impl Borrow<Modifiers>, key: impl Borrow<Code>) -> bool {
        // Should be a const but const bit_or doesn't work here.
        let base_mods = Modifiers::SHIFT | Modifiers::CONTROL | Modifiers::ALT | Modifiers::META;
        let modifiers = modifiers.borrow();
        let key = key.borrow();
        self.mods == *modifiers & base_mods && self.key == *key
    }

    /// Converts this hotkey into a string.
    pub fn into_string(self) -> String {
        let mut hotkey = String::new();
        if self.mods.contains(Modifiers::SHIFT) {
            hotkey.push_str("shift+")
        }
        if self.mods.contains(Modifiers::CONTROL) {
            hotkey.push_str("control+")
        }
        if self.mods.contains(Modifiers::ALT) {
            hotkey.push_str("alt+")
        }
        if self.mods.contains(Modifiers::META) {
            hotkey.push_str("meta+")
        }
        hotkey.push_str(&self.key.to_string());
        hotkey
    }
}

impl Display for HotKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.into_string())
    }
}

// HotKey::from_str is available to be backward
// compatible with tauri and it also open the option
// to generate hotkey from string
impl FromStr for HotKey {
    type Err = HotKeyParseError;
    fn from_str(hotkey_string: &str) -> Result<Self, Self::Err> {
        parse_hotkey(hotkey_string)
    }
}

impl TryFrom<&str> for HotKey {
    type Error = HotKeyParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        parse_hotkey(value)
    }
}

impl TryFrom<String> for HotKey {
    type Error = HotKeyParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        parse_hotkey(&value)
    }
}

fn parse_hotkey(hotkey: &str) -> Result<HotKey, HotKeyParseError> {
    let tokens = hotkey.split('+').collect::<Vec<&str>>();

    let mut mods = Modifiers::empty();
    let mut key = None;

    match tokens.len() {
        // single key hotkey
        1 => {
            key = Some(parse_key(tokens[0])?);
        }
        // modifiers and key comobo hotkey
        _ => {
            for raw in tokens {
                let token = raw.trim();

                if token.is_empty() {
                    return Err(HotKeyParseError::EmptyToken(hotkey.to_string()));
                }

                if key.is_some() {
                    // At this point we have parsed the modifiers and a main key, so by reaching
                    // this code, the function either received more than one main key or
                    //  the hotkey is not in the right order
                    // examples:
                    // 1. "Ctrl+Shift+C+A" => only one main key should be allowd.
                    // 2. "Ctrl+C+Shift" => wrong order
                    return Err(HotKeyParseError::InvalidFormat(hotkey.to_string()));
                }

                match token.to_uppercase().as_str() {
                    "OPTION" | "ALT" => {
                        mods |= Modifiers::ALT;
                    }
                    "CONTROL" | "CTRL" => {
                        mods |= Modifiers::CONTROL;
                    }
                    "COMMAND" | "CMD" | "SUPER" | "META" => {
                        mods |= Modifiers::META;
                    }
                    "SHIFT" => {
                        mods |= Modifiers::SHIFT;
                    }
                    #[cfg(target_os = "macos")]
                    "COMMANDORCONTROL" | "COMMANDORCTRL" | "CMDORCTRL" | "CMDORCONTROL" => {
                        mods |= Modifiers::META;
                    }
                    #[cfg(not(target_os = "macos"))]
                    "COMMANDORCONTROL" | "COMMANDORCTRL" | "CMDORCTRL" | "CMDORCONTROL" => {
                        mods |= Modifiers::CONTROL;
                    }
                    _ => {
                        key = Some(parse_key(token)?);
                    }
                }
            }
        }
    }

    Ok(HotKey::new(
        Some(mods),
        key.ok_or_else(|| HotKeyParseError::InvalidFormat(hotkey.to_string()))?,
    ))
}

#[allow(deprecated)]
fn parse_key(key: &str) -> Result<Code, HotKeyParseError> {
    use Code::*;
    match key.to_uppercase().as_str() {
        "BACKQUOTE" | "`" => Ok(Backquote),
        "BACKSLASH" | "\\" => Ok(Backslash),
        "BRACKETLEFT" | "[" => Ok(BracketLeft),
        "BRACKETRIGHT" | "]" => Ok(BracketRight),
        "PAUSE" | "PAUSEBREAK" => Ok(Pause),
        "COMMA" | "," => Ok(Comma),
        "DIGIT0" | "0" => Ok(Digit0),
        "DIGIT1" | "1" => Ok(Digit1),
        "DIGIT2" | "2" => Ok(Digit2),
        "DIGIT3" | "3" => Ok(Digit3),
        "DIGIT4" | "4" => Ok(Digit4),
        "DIGIT5" | "5" => Ok(Digit5),
        "DIGIT6" | "6" => Ok(Digit6),
        "DIGIT7" | "7" => Ok(Digit7),
        "DIGIT8" | "8" => Ok(Digit8),
        "DIGIT9" | "9" => Ok(Digit9),
        "EQUAL" | "=" => Ok(Equal),
        "INTLBACKSLASH" => Ok(IntlBackslash),
        "INTLRO" => Ok(IntlRo),
        "INTLYEN" => Ok(IntlYen),
        "KEYA" | "A" => Ok(KeyA),
        "KEYB" | "B" => Ok(KeyB),
        "KEYC" | "C" => Ok(KeyC),
        "KEYD" | "D" => Ok(KeyD),
        "KEYE" | "E" => Ok(KeyE),
        "KEYF" | "F" => Ok(KeyF),
        "KEYG" | "G" => Ok(KeyG),
        "KEYH" | "H" => Ok(KeyH),
        "KEYI" | "I" => Ok(KeyI),
        "KEYJ" | "J" => Ok(KeyJ),
        "KEYK" | "K" => Ok(KeyK),
        "KEYL" | "L" => Ok(KeyL),
        "KEYM" | "M" => Ok(KeyM),
        "KEYN" | "N" => Ok(KeyN),
        "KEYO" | "O" => Ok(KeyO),
        "KEYP" | "P" => Ok(KeyP),
        "KEYQ" | "Q" => Ok(KeyQ),
        "KEYR" | "R" => Ok(KeyR),
        "KEYS" | "S" => Ok(KeyS),
        "KEYT" | "T" => Ok(KeyT),
        "KEYU" | "U" => Ok(KeyU),
        "KEYV" | "V" => Ok(KeyV),
        "KEYW" | "W" => Ok(KeyW),
        "KEYX" | "X" => Ok(KeyX),
        "KEYY" | "Y" => Ok(KeyY),
        "KEYZ" | "Z" => Ok(KeyZ),
        "MINUS" | "-" => Ok(Minus),
        "PERIOD" | "." => Ok(Period),
        "QUOTE" | "'" => Ok(Quote),
        "SEMICOLON" | ";" => Ok(Semicolon),
        "SLASH" | "/" => Ok(Slash),
        "ALTLEFT" => Ok(AltLeft),
        "ALTRIGHT" => Ok(AltRight),
        "BACKSPACE" => Ok(Backspace),
        "CAPSLOCK" => Ok(CapsLock),
        "CONTEXTMENU" => Ok(ContextMenu),
        "CONTROLLEFT" => Ok(ControlLeft),
        "CONTROLRIGHT" => Ok(ControlRight),
        "ENTER" => Ok(Enter),
        "METALEFT" => Ok(MetaLeft),
        "METARIGHT" => Ok(MetaRight),
        "SHIFTLEFT" => Ok(ShiftLeft),
        "SHIFTRIGHT" => Ok(ShiftRight),
        "SPACE" => Ok(Space),
        "TAB" => Ok(Tab),
        "CONVERT" => Ok(Convert),
        "KANAMODE" => Ok(KanaMode),
        "LANG1" => Ok(Lang1),
        "LANG2" => Ok(Lang2),
        "LANG3" => Ok(Lang3),
        "LANG4" => Ok(Lang4),
        "LANG5" => Ok(Lang5),
        "NONCONVERT" => Ok(NonConvert),
        "DELETE" => Ok(Delete),
        "END" => Ok(End),
        "HELP" => Ok(Help),
        "HOME" => Ok(Home),
        "INSERT" => Ok(Insert),
        "PAGEDOWN" => Ok(PageDown),
        "PAGEUP" => Ok(PageUp),
        "PRINTSCREEN" => Ok(PrintScreen),
        "SCROLLLOCK" => Ok(ScrollLock),
        "ARROWDOWN" | "DOWN" => Ok(ArrowDown),
        "ARROWLEFT" | "LEFT" => Ok(ArrowLeft),
        "ARROWRIGHT" | "RIGHT" => Ok(ArrowRight),
        "ARROWUP" | "UP" => Ok(ArrowUp),
        "NUMLOCK" => Ok(NumLock),
        "NUMPAD0" | "NUM0" => Ok(Numpad0),
        "NUMPAD1" | "NUM1" => Ok(Numpad1),
        "NUMPAD2" | "NUM2" => Ok(Numpad2),
        "NUMPAD3" | "NUM3" => Ok(Numpad3),
        "NUMPAD4" | "NUM4" => Ok(Numpad4),
        "NUMPAD5" | "NUM5" => Ok(Numpad5),
        "NUMPAD6" | "NUM6" => Ok(Numpad6),
        "NUMPAD7" | "NUM7" => Ok(Numpad7),
        "NUMPAD8" | "NUM8" => Ok(Numpad8),
        "NUMPAD9" | "NUM9" => Ok(Numpad9),
        "NUMPADADD" | "NUMADD" | "NUMPADPLUS" | "NUMPLUS" => Ok(NumpadAdd),
        "NUMPADBACKSPACE" => Ok(NumpadBackspace),
        "NUMPADCLEAR" | "NUMCLEAR" => Ok(NumpadClear),
        "NUMPADCLEARENTRY" => Ok(NumpadClearEntry),
        "NUMPADCOMMA" => Ok(NumpadComma),
        "NUMPADDECIMAL" | "NUMDECIMAL" => Ok(NumpadDecimal),
        "NUMPADDIVIDE" | "NUMDIVIDE" => Ok(NumpadDivide),
        "NUMPADENTER" | "NUMENTER" => Ok(NumpadEnter),
        "NUMPADEQUAL" | "NUMEQUAL" => Ok(NumpadEqual),
        "NUMPADHASH" => Ok(NumpadHash),
        "NUMPADMEMORYADD" => Ok(NumpadMemoryAdd),
        "NUMPADMEMORYCLEAR" => Ok(NumpadMemoryClear),
        "NUMPADMEMORYRECALL" => Ok(NumpadMemoryRecall),
        "NUMPADMEMORYSTORE" => Ok(NumpadMemoryStore),
        "NUMPADMEMORYSUBTRACT" => Ok(NumpadMemorySubtract),
        "NUMPADMULTIPLY" | "NUMMULTIPLY" => Ok(NumpadMultiply),
        "NUMPADPARENLEFT" => Ok(NumpadParenLeft),
        "NUMPADPARENRIGHT" => Ok(NumpadParenRight),
        "NUMPADSTAR" => Ok(NumpadStar),
        "NUMPADSUBTRACT" | "NUMSUBTRACT" => Ok(NumpadSubtract),
        "ESCAPE" | "ESC" => Ok(Escape),
        "FN" => Ok(Fn),
        "FNLOCK" => Ok(FnLock),
        "BROWSERBACK" => Ok(BrowserBack),
        "BROWSERFAVORITES" => Ok(BrowserFavorites),
        "BROWSERFORWARD" => Ok(BrowserForward),
        "BROWSERHOME" => Ok(BrowserHome),
        "BROWSERREFRESH" => Ok(BrowserRefresh),
        "BROWSERSEARCH" => Ok(BrowserSearch),
        "BROWSERSTOP" => Ok(BrowserStop),
        "EJECT" => Ok(Eject),
        "LAUNCHAPP1" | "LAUNCHAPPLICATION1" | "MYCOMPUTER" => Ok(LaunchApp1),
        "LAUNCHAPP2" | "LAUNCHAPPLICATION2" | "CALCULATOR" => Ok(LaunchApp2),
        "LAUNCHMAIL" => Ok(LaunchMail),
        "MEDIASELECT" | "LAUNCHMEDIAPLAYER" => Ok(MediaSelect),
        "POWER" => Ok(Power),
        "SLEEP" => Ok(Sleep),
        "WAKEUP" => Ok(WakeUp),
        "HYPER" => Ok(Hyper),
        "SUPER" => Ok(Super),
        "TURBO" => Ok(Turbo),
        "ABORT" => Ok(Abort),
        "RESUME" => Ok(Resume),
        "SUSPEND" => Ok(Suspend),
        "AGAIN" => Ok(Again),
        "COPY" => Ok(Copy),
        "CUT" => Ok(Cut),
        "FIND" => Ok(Find),
        "OPEN" => Ok(Open),
        "PASTE" => Ok(Paste),
        "PROPS" => Ok(Props),
        "SELECT" => Ok(Select),
        "UNDO" => Ok(Undo),
        "HIRAGANA" => Ok(Hiragana),
        "KATAKANA" => Ok(Katakana),
        "UNIDENTIFIED" => Ok(Unidentified),
        "F1" => Ok(F1),
        "F2" => Ok(F2),
        "F3" => Ok(F3),
        "F4" => Ok(F4),
        "F5" => Ok(F5),
        "F6" => Ok(F6),
        "F7" => Ok(F7),
        "F8" => Ok(F8),
        "F9" => Ok(F9),
        "F10" => Ok(F10),
        "F11" => Ok(F11),
        "F12" => Ok(F12),
        "AUDIOVOLUMEDOWN" | "VOLUMEDOWN" => Ok(AudioVolumeDown),
        "AUDIOVOLUMEUP" | "VOLUMEUP" => Ok(AudioVolumeUp),
        "AUDIOVOLUMEMUTE" | "VOLUMEMUTE" => Ok(AudioVolumeMute),
        "MEDIAPLAY" => Ok(MediaPlay),
        "MEDIAPAUSE" => Ok(MediaPause),
        "MEDIAPLAYPAUSE" => Ok(MediaPlayPause),
        "MEDIASTOP" => Ok(MediaStop),
        "MEDIATRACKNEXT" => Ok(MediaTrackNext),
        "MEDIATRACKPREV" | "MEDIATRACKPREVIOUS" => Ok(MediaTrackPrevious),
        "F13" => Ok(F13),
        "F14" => Ok(F14),
        "F15" => Ok(F15),
        "F16" => Ok(F16),
        "F17" => Ok(F17),
        "F18" => Ok(F18),
        "F19" => Ok(F19),
        "F20" => Ok(F20),
        "F21" => Ok(F21),
        "F22" => Ok(F22),
        "F23" => Ok(F23),
        "F24" => Ok(F24),
        "F25" => Ok(F25),
        "F26" => Ok(F26),
        "F27" => Ok(F27),
        "F28" => Ok(F28),
        "F29" => Ok(F29),
        "F30" => Ok(F30),
        "F31" => Ok(F31),
        "F32" => Ok(F32),
        "F33" => Ok(F33),
        "F34" => Ok(F34),
        "F35" => Ok(F35),
        "BRIGHTNESSDOWN" => Ok(BrightnessDown),
        "BRIGHTNESSUP" => Ok(BrightnessUp),
        "DISPLAYTOGGLEINTEXT" => Ok(DisplayToggleIntExt),
        "KEYBOARDLAYOUTSELECT" => Ok(KeyboardLayoutSelect),
        "LAUNCHASSISTANT" => Ok(LaunchAssistant),
        "LAUNCHCONTROLPANEL" => Ok(LaunchControlPanel),
        "LAUNCHSCREENSAVER" => Ok(LaunchScreenSaver),
        "MAILFORWARD" => Ok(MailForward),
        "MAILREPLY" => Ok(MailReply),
        "MAILSEND" => Ok(MailSend),
        "MEDIAFASTFORWARD" => Ok(MediaFastForward),
        "MEDIARECORD" => Ok(MediaRecord),
        "MEDIAREWIND" => Ok(MediaRewind),
        "MICROPHONEMUTETOGGLE" => Ok(MicrophoneMuteToggle),
        "PRIVACYSCREENTOGGLE" => Ok(PrivacyScreenToggle),
        "KEYBOARDBACKLIGHTTOGGLE" => Ok(KeyboardBacklightToggle),
        "SELECTTASK" => Ok(SelectTask),
        "SHOWALLWINDOWS" => Ok(ShowAllWindows),
        "ZOOMTOGGLE" => Ok(ZoomToggle),

        _ => Err(HotKeyParseError::UnsupportedKey(key.to_string())),
    }
}

#[test]
fn test_parse_hotkey() {
    macro_rules! assert_parse_hotkey {
        ($key:literal, $lrh:expr) => {
            let r = parse_hotkey($key).unwrap();
            let l = $lrh;
            assert_eq!(r.mods, l.mods);
            assert_eq!(r.key, l.key);
        };
    }

    assert_parse_hotkey!(
        "KeyX",
        HotKey {
            mods: Modifiers::empty(),
            key: Code::KeyX,
            repeat: false,
            id: 0,
        }
    );

    assert_parse_hotkey!(
        "CTRL+KeyX",
        HotKey {
            mods: Modifiers::CONTROL,
            key: Code::KeyX,
            repeat: false,
            id: 0,
        }
    );

    assert_parse_hotkey!(
        "SHIFT+KeyC",
        HotKey {
            mods: Modifiers::SHIFT,
            key: Code::KeyC,
            repeat: false,
            id: 0,
        }
    );

    assert_parse_hotkey!(
        "SHIFT+KeyC",
        HotKey {
            mods: Modifiers::SHIFT,
            key: Code::KeyC,
            repeat: false,
            id: 0,
        }
    );

    assert_parse_hotkey!(
        "meta+ctrl+SHIFT+alt+ArrowUp",
        HotKey {
            mods: Modifiers::META | Modifiers::CONTROL | Modifiers::SHIFT | Modifiers::ALT,
            key: Code::ArrowUp,
            repeat: false,
            id: 0,
        }
    );
    assert_parse_hotkey!(
        "Digit5",
        HotKey {
            mods: Modifiers::empty(),
            key: Code::Digit5,
            repeat: false,
            id: 0,
        }
    );
    assert_parse_hotkey!(
        "KeyG",
        HotKey {
            mods: Modifiers::empty(),
            key: Code::KeyG,
            repeat: false,
            id: 0,
        }
    );

    assert_parse_hotkey!(
        "SHiFT+F12",
        HotKey {
            mods: Modifiers::SHIFT,
            key: Code::F12,
            repeat: false,
            id: 0,
        }
    );

    assert_parse_hotkey!(
        "CmdOrCtrl+Space",
        HotKey {
            #[cfg(target_os = "macos")]
            mods: Modifiers::META,
            #[cfg(not(target_os = "macos"))]
            mods: Modifiers::CONTROL,
            key: Code::Space,
            repeat: false,
            id: 0,
        }
    );

    // Ensure that if it is just multiple modifiers, we do not panic.
    // This would be a regression if this happened.
    if HotKey::from_str("Shift+Ctrl").is_ok() {
        panic!("This is not a valid hotkey");
    }
}

#[test]
fn test_equality() {
    let h1 = parse_hotkey("Shift+KeyR").unwrap();
    let h2 = parse_hotkey("Shift+KeyR").unwrap();
    let h3 = HotKey::new(Some(Modifiers::SHIFT), Code::KeyR);
    let h4 = parse_hotkey("Alt+KeyR").unwrap();
    let h5 = parse_hotkey("Alt+KeyR").unwrap();
    let h6 = parse_hotkey("KeyR").unwrap();

    assert!(h1 == h2 && h2 == h3 && h3 != h4 && h4 == h5 && h5 != h6);
    assert!(
        h1.id() == h2.id()
            && h2.id() == h3.id()
            && h3.id() != h4.id()
            && h4.id() == h5.id()
            && h5.id() != h6.id()
    );
}

#[test]
fn repeat_does_not_affect_identity() {
    use std::collections::HashSet;

    let hotkey = HotKey::new(Some(Modifiers::SHIFT), Code::KeyR);
    let repeating = HotKey::new_with_repeat(Some(Modifiers::SHIFT), Code::KeyR, true);
    assert!(!hotkey.repeat);
    assert!(repeating.repeat);
    assert_eq!(hotkey, repeating);
    assert_eq!(hotkey.id(), repeating.id());

    let mut hotkeys = HashSet::new();
    assert!(hotkeys.insert(repeating));
    assert!(!hotkeys.insert(hotkey));
    assert!(hotkeys.get(&hotkey).unwrap().repeat);
    assert!(hotkeys.remove(&hotkey));
}
