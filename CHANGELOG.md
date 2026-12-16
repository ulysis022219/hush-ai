# Changelog

Short notes for each release. The app shows them when it updates.

## 1.2.4

- **The white window after starting with your computer is fixed for any way it opens.** The window could appear blank by itself after login, without going through Hush's own open path, so the 1.2.3 recovery never ran. Hush now watches the window: every time it appears, Hush wakes its view, checks that the page really draws, and reloads the page if it does not. The log notes each step.

## 1.2.3

- **Only my voice.** Settings › Only my voice lowers or cuts the room while you are not speaking, so people nearby stay out of your call. It keeps whoever is closest to the microphone.
- **What they heard.** Settings › What they heard keeps the last 10, 30 or 60 seconds of your microphone and of what Hush AI Microphone sent, in memory, so you can listen back after a call.
- **A white window after starting with your computer now recovers by itself.** When Hush AI starts hidden at login and its window opens blank, Hush redraws the window, or reloads it if it never finished starting.
- **A log for problems.** Hush AI now keeps a short log, `hush.log`, in `%LOCALAPPDATA%\ai.hush.desktop\logs` on Windows. It notes start-up, the window and the audio devices, so a problem that only happens after a restart can be traced.

## 1.2.2

- **No more white window at startup on Windows.** Hush AI could freeze on a blank window once setup was done, when the engine and the window waited on each other ([#13](https://github.com/alshell7/hush-ai/issues/13)).
- **Choose RE-USE's depth and look-ahead.** Settings › Audio now lets you pick 3 to 12 layers and up to 2 frames of look-ahead for NVIDIA RE-USE ([#11](https://github.com/alshell7/hush-ai/issues/11)). Efficient (DeepFilterNet 3) stays the default.
- Updates for this build come from [ulysis022219/hush-ai](https://github.com/ulysis022219/hush-ai).

## 1.2.1

- **Noise cancellation off no longer silences you.** Hush AI Microphone passes your voice through as it is, so you never have to switch microphones.
- **Hush AI Speaker on Windows.** Install VB-Audio's free Hi-Fi Cable and Hush names it Hush AI Speaker for you, in one click.
- **A smoother notch.** It morphs without squashing, and its switches respond at once.
- The update button no longer runs into the tabs on Windows.

## 1.2.0

- **Talk both ways.** Live Translate now translates the other side too: they hear you in their language, and you read them in yours.
- **Hush AI Speaker.** Choose it as the speaker in your meeting app and Hush cleans their noisy voice before you hear it. Voice-over plays the translation over their voice, like an interpreter.
- **Conversations.** Every call is kept as a conversation, grouped by meeting, with search, stars, filters and export.
- **The notch.** Hush sits at the top of your screen, wakes up in calls and opens when you point at it. Prefer the tray widget? It is one setting away.
- **Privacy.** Hide Hush from screenshots, screen sharing and recordings.
- **Calendar filter** in Meetings, and tray icons that are easy to see on light and dark bars.

## 1.1.0

- **DeepFilterNet 3** is the new default engine: full band, one CPU thread. NVIDIA RE-USE stays one click away.
- **Studio** cleans recordings and videos you drop on it, or a recording you make.
- **Meetings** follows your Google Calendars and turns Hush on before calls.
- **Live Translate** (Preview): speak your language and the call hears theirs.

## 1.0.0

- First public release: real-time noise cancellation with NVIDIA RE-USE and Hush AI Microphone.
