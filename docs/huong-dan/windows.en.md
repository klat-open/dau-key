# Dấu Key guide for Windows

Version {phien_ban}. For Windows 7 and later.

## Getting started

1. Open `daukey.exe`. The portable version runs right away, with nothing to install.
2. If another Vietnamese input method is running, Dấu Key asks whether to close it. Run only one at a time.
3. The icon by the clock shows the current mode: a red **V** is Vietnamese, a blue **E** is English.

| To do this | Do that |
| --- | --- |
| Switch between Vietnamese and English | Press Ctrl+Shift, or click the icon by the clock |
| Open the control panel | Double-click the icon, or open `daukey.exe` again |
| Open the quick menu | Right-click the icon |
| Turn the current word back into the keys you pressed | Ctrl+Alt |

The file is not digitally signed yet, so Windows may show a warning the first time.

## Typing marks

| Effect | Telex | VNI |
| --- | --- | --- |
| Sắc, huyền, hỏi, ngã, nặng | `s` `f` `r` `x` `j` | `1` `2` `3` `4` `5` |
| Remove the tone | `z` | `0` |
| â, ê, ô | `aa` `ee` `oo` | `a6` `e6` `o6` |
| ơ, ư | `ow` `uw`, or `w` alone for ư | `o7` `u7` |
| ă | `aw` | `a8` |
| đ | `dd` | `d9` |

- Telex example: `tieengs Vieetj` gives "tiếng Việt". Type the mark right after the vowel or at the end of the word.
- Press a mark key again to cancel it: `tesst` gives "test".
- Words that are not Vietnamese go back to the keys you typed when you press Space. Many English words such as `different` and `office` are kept intact too.
- To always keep a word as typed, add it to "Keep these words as typed" on the **Typing** tab.

The **Typing** tab also has VIQR and other input methods, charsets, modern (hoà) or old (hòa) tone placement, and automatic capitals.

## Macros

On the **Macros** tab, enter an abbreviation and its text, then click **Add / Update**. The text can have several lines.

- `vn` and Space gives "Việt Nam". `VN` gives "VIỆT NAM".
- Press Backspace right after an expansion to get the abbreviation back. Press Space to keep it, or edit it into another abbreviation.
- **Import** reads UniKey and EVKey macro files.

## Shorthand

Shorthand lets you type part of each syllable. Turn it on in the **Shorthand** tab, which also shows the rules and a box to try them. With Telex, `tilf` gives "tiền", `nguwiif` gives "người", `phuwgg` gives "phương".

## Hotkeys

The **Hotkeys** tab has 18 functions. Click a button, then press the new keys. Two functions cannot share a hotkey.

## Per-application settings

On the **Applications** tab, pick the `.exe` name, set the mode, input method, charset and way to send text, then click **Save**.

- **Leave alone (exclude)**: for games. The application receives every key, including Dấu Key hotkeys.
- **Macros in excluded applications too**: for command-line windows, when macros are all you need.
- Dấu Key pauses when the window uses a Japanese, Chinese or Korean keyboard. You can turn this off on the same tab.

## Converting text

The **Convert** tab converts text, the clipboard, or `.txt` and `.rtf` files between charsets such as TCVN3, VNI and Unicode. For a quick conversion, select the text and press Ctrl+Shift+F9.

## Moving settings to another computer

The **Import / Export** tab writes settings, hotkeys and macros to one file. Open that file on the other computer with **Import from file**.

## New versions and privacy

- Dấu Key does not store or send what you type.
- Dấu Key only uses the network when you turn on **Check for new versions** or click **Check now** on the **About** tab. It then asks `api.github.com` for the list of releases.
- When there is a new version, Dấu Key only tells you, and opens the download page if you agree. It never downloads or installs by itself.

## Troubleshooting

| Problem | What to do |
| --- | --- |
| Letters are doubled or lost in one application | **Applications** tab: set "How to send text" for it to "Cancel autofill first", then try "Through the clipboard" |
| Cannot type in an application that runs as administrator | **System** tab: click "Restart as administrator" |
| No marks anywhere | Check that the icon is **V** and that no other input method is running |
| An English word still gets marks | Press Ctrl+Alt, or add the word to the list of words to keep |
| Back to the original settings | **System** tab: click "Reset to defaults". Macros are kept |

Settings are next to `daukey.exe` in the portable version, or in `%APPDATA%\DauKey` when installed.
