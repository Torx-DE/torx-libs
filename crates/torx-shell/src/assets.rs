//! Embedded brand assets compiled into the shell binary: zero external
//! dependencies for the first-run look. The desktop mark is a dark navy
//! app icon with the flower silhouette filled by a blue-to-orange sunset
//! gradient, plus a transparent watermark variant for wallpaper/splash.

/// The app icon (512×512, rounded dark background included).
pub const TORX_LOGO_PNG: &[u8] = include_bytes!("../assets/torx-logo.png");

/// The transparent flower mark (512×512): splash, top bar.
pub const TORX_MARK_PNG: &[u8] = include_bytes!("../assets/torx-mark.png");

/// The dimmed flower watermark (512×512, baked ~38% alpha).
pub const TORX_MARK_DIM_PNG: &[u8] = include_bytes!("../assets/torx-mark-dim.png");

/// The session wallpaper (1920×1080): the brand scene with the centered
/// logo; scaled cover-style onto the output by the icon path.
pub const TORX_WALLPAPER_PNG: &[u8] = include_bytes!("../assets/torx-wallpaper.png");

// Papirus app icons, rasterized from SVG ahead of time. Source:
// github.com/PapirusDevelopmentTeam/papirus-icon-theme (GPL-3.0),
// see assets/icons/app/CREDITS.md.
pub const APP_AUDACIOUS_PNG: &[u8] = include_bytes!("../assets/icons/app/audacious.png");
pub const APP_BLENDER_PNG: &[u8] = include_bytes!("../assets/icons/app/blender.png");
pub const APP_BRAVE_BROWSER_PNG: &[u8] = include_bytes!("../assets/icons/app/brave-browser.png");
pub const APP_BTOP_PNG: &[u8] = include_bytes!("../assets/icons/app/btop.png");
pub const APP_CHROMIUM_PNG: &[u8] = include_bytes!("../assets/icons/app/chromium.png");
pub const APP_CHROMIUM_BROWSER_PNG: &[u8] = include_bytes!("../assets/icons/app/chromium-browser.png");
pub const APP_CLEMENTINE_PNG: &[u8] = include_bytes!("../assets/icons/app/clementine.png");
pub const APP_CODE_PNG: &[u8] = include_bytes!("../assets/icons/app/code.png");
pub const APP_COM_OBSPROJECT_STUDIO_PNG: &[u8] = include_bytes!("../assets/icons/app/com.obsproject.Studio.png");
pub const APP_COM_SPOTIFY_CLIENT_PNG: &[u8] = include_bytes!("../assets/icons/app/com.spotify.Client.png");
pub const APP_DELUGE_PNG: &[u8] = include_bytes!("../assets/icons/app/deluge.png");
pub const APP_DISCORD_PNG: &[u8] = include_bytes!("../assets/icons/app/discord.png");
pub const APP_EOG_PNG: &[u8] = include_bytes!("../assets/icons/app/eog.png");
pub const APP_EVINCE_PNG: &[u8] = include_bytes!("../assets/icons/app/evince.png");
pub const APP_FILE_ROLLER_PNG: &[u8] = include_bytes!("../assets/icons/app/file-roller.png");
pub const APP_FIREFOX_PNG: &[u8] = include_bytes!("../assets/icons/app/firefox.png");
pub const APP_FIREFOX_ESR_PNG: &[u8] = include_bytes!("../assets/icons/app/firefox-esr.png");
pub const APP_FLAMESHOT_PNG: &[u8] = include_bytes!("../assets/icons/app/flameshot.png");
pub const APP_GEDIT_PNG: &[u8] = include_bytes!("../assets/icons/app/gedit.png");
pub const APP_GIMP_PNG: &[u8] = include_bytes!("../assets/icons/app/gimp.png");
pub const APP_GNOME_CONTROL_CENTER_PNG: &[u8] = include_bytes!("../assets/icons/app/gnome-control-center.png");
pub const APP_GNOME_TERMINAL_PNG: &[u8] = include_bytes!("../assets/icons/app/gnome-terminal.png");
pub const APP_GOOGLE_CHROME_PNG: &[u8] = include_bytes!("../assets/icons/app/google-chrome.png");
pub const APP_GVIM_PNG: &[u8] = include_bytes!("../assets/icons/app/gvim.png");
pub const APP_GWENVIEW_PNG: &[u8] = include_bytes!("../assets/icons/app/gwenview.png");
pub const APP_HTOP_PNG: &[u8] = include_bytes!("../assets/icons/app/htop.png");
pub const APP_INKSCAPE_PNG: &[u8] = include_bytes!("../assets/icons/app/inkscape.png");
pub const APP_JAVA_PNG: &[u8] = include_bytes!("../assets/icons/app/java.png");
pub const APP_KATE_PNG: &[u8] = include_bytes!("../assets/icons/app/kate.png");
pub const APP_KCALC_PNG: &[u8] = include_bytes!("../assets/icons/app/kcalc.png");
pub const APP_KEEPASSXC_PNG: &[u8] = include_bytes!("../assets/icons/app/keepassxc.png");
pub const APP_KITTY_PNG: &[u8] = include_bytes!("../assets/icons/app/kitty.png");
pub const APP_KONSOLE_PNG: &[u8] = include_bytes!("../assets/icons/app/konsole.png");
pub const APP_KRITA_PNG: &[u8] = include_bytes!("../assets/icons/app/krita.png");
pub const APP_KWRITE_PNG: &[u8] = include_bytes!("../assets/icons/app/kwrite.png");
pub const APP_LIBREOFFICE_PNG: &[u8] = include_bytes!("../assets/icons/app/libreoffice.png");
pub const APP_LIBREOFFICE_CALC_PNG: &[u8] = include_bytes!("../assets/icons/app/libreoffice-calc.png");
pub const APP_LIBREOFFICE_DRAW_PNG: &[u8] = include_bytes!("../assets/icons/app/libreoffice-draw.png");
pub const APP_LIBREOFFICE_IMPRESS_PNG: &[u8] = include_bytes!("../assets/icons/app/libreoffice-impress.png");
pub const APP_LIBREOFFICE_STARTCENTER_PNG: &[u8] = include_bytes!("../assets/icons/app/libreoffice-startcenter.png");
pub const APP_LIBREOFFICE_WRITER_PNG: &[u8] = include_bytes!("../assets/icons/app/libreoffice-writer.png");
pub const APP_LUTRIS_PNG: &[u8] = include_bytes!("../assets/icons/app/lutris.png");
pub const APP_MICROSOFT_EDGE_PNG: &[u8] = include_bytes!("../assets/icons/app/microsoft-edge.png");
pub const APP_MPV_PNG: &[u8] = include_bytes!("../assets/icons/app/mpv.png");
pub const APP_NAUTILUS_PNG: &[u8] = include_bytes!("../assets/icons/app/nautilus.png");
pub const APP_NEMO_PNG: &[u8] = include_bytes!("../assets/icons/app/nemo.png");
pub const APP_OBS_PNG: &[u8] = include_bytes!("../assets/icons/app/obs.png");
pub const APP_OKULAR_PNG: &[u8] = include_bytes!("../assets/icons/app/okular.png");
pub const APP_OPERA_PNG: &[u8] = include_bytes!("../assets/icons/app/opera.png");
pub const APP_ORG_CHROMIUM_CHROMIUM_PNG: &[u8] = include_bytes!("../assets/icons/app/org.chromium.Chromium.png");
pub const APP_ORG_GNOME_CALCULATOR_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Calculator.png");
pub const APP_ORG_GNOME_EVINCE_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Evince.png");
pub const APP_ORG_GNOME_FILEROLLER_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.FileRoller.png");
pub const APP_ORG_GNOME_LOUPE_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Loupe.png");
pub const APP_ORG_GNOME_NAUTILUS_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Nautilus.png");
pub const APP_ORG_GNOME_SETTINGS_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Settings.png");
pub const APP_ORG_GNOME_SNAPSHOT_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Snapshot.png");
pub const APP_ORG_GNOME_SOFTWARE_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Software.png");
pub const APP_ORG_GNOME_SYSTEMMONITOR_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.SystemMonitor.png");
pub const APP_ORG_GNOME_TERMINAL_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.Terminal.png");
pub const APP_ORG_GNOME_TEXTEDITOR_PNG: &[u8] = include_bytes!("../assets/icons/app/org.gnome.TextEditor.png");
pub const APP_ORG_KDE_ARK_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.ark.png");
pub const APP_ORG_KDE_DOLPHIN_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.dolphin.png");
pub const APP_ORG_KDE_GWENVIEW_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.gwenview.png");
pub const APP_ORG_KDE_KATE_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.kate.png");
pub const APP_ORG_KDE_KCALC_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.kcalc.png");
pub const APP_ORG_KDE_KONSOLE_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.konsole.png");
pub const APP_ORG_KDE_KRITA_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.krita.png");
pub const APP_ORG_KDE_KWRITE_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.kwrite.png");
pub const APP_ORG_KDE_OKULAR_PNG: &[u8] = include_bytes!("../assets/icons/app/org.kde.okular.png");
pub const APP_ORG_KEEPASSXC_KEEPASSXC_PNG: &[u8] = include_bytes!("../assets/icons/app/org.keepassxc.KeePassXC.png");
pub const APP_ORG_MOZILLA_THUNDERBIRD_PNG: &[u8] = include_bytes!("../assets/icons/app/org.mozilla.Thunderbird.png");
pub const APP_ORG_QBITTORRENT_QBITTORRENT_PNG: &[u8] = include_bytes!("../assets/icons/app/org.qbittorrent.qBittorrent.png");
pub const APP_ORG_SIGNAL_SIGNAL_PNG: &[u8] = include_bytes!("../assets/icons/app/org.signal.Signal.png");
pub const APP_ORG_TELEGRAM_DESKTOP_PNG: &[u8] = include_bytes!("../assets/icons/app/org.telegram.desktop.png");
pub const APP_ORG_VIDEOLAN_VLC_PNG: &[u8] = include_bytes!("../assets/icons/app/org.videolan.VLC.png");
pub const APP_PIDGIN_PNG: &[u8] = include_bytes!("../assets/icons/app/pidgin.png");
pub const APP_PLASMA_PNG: &[u8] = include_bytes!("../assets/icons/app/plasma.png");
pub const APP_QBITTORRENT_PNG: &[u8] = include_bytes!("../assets/icons/app/qbittorrent.png");
pub const APP_RHYTHMBOX_PNG: &[u8] = include_bytes!("../assets/icons/app/rhythmbox.png");
pub const APP_SLACK_PNG: &[u8] = include_bytes!("../assets/icons/app/slack.png");
pub const APP_SPOTIFY_PNG: &[u8] = include_bytes!("../assets/icons/app/spotify.png");
pub const APP_STEAM_PNG: &[u8] = include_bytes!("../assets/icons/app/steam.png");
pub const APP_STRAWBERRY_PNG: &[u8] = include_bytes!("../assets/icons/app/strawberry.png");
pub const APP_SUBLIME_TEXT_PNG: &[u8] = include_bytes!("../assets/icons/app/sublime-text.png");
pub const APP_SYSTEMSETTINGS_PNG: &[u8] = include_bytes!("../assets/icons/app/systemsettings.png");
pub const APP_TELEGRAM_PNG: &[u8] = include_bytes!("../assets/icons/app/telegram.png");
pub const APP_THUNAR_PNG: &[u8] = include_bytes!("../assets/icons/app/thunar.png");
pub const APP_THUNDERBIRD_PNG: &[u8] = include_bytes!("../assets/icons/app/thunderbird.png");
pub const APP_TILIX_PNG: &[u8] = include_bytes!("../assets/icons/app/tilix.png");
pub const APP_TRANSMISSION_PNG: &[u8] = include_bytes!("../assets/icons/app/transmission.png");
pub const APP_US_ZOOM_ZOOM_PNG: &[u8] = include_bytes!("../assets/icons/app/us.zoom.Zoom.png");
pub const APP_VIRTUALBOX_PNG: &[u8] = include_bytes!("../assets/icons/app/virtualbox.png");
pub const APP_VIVALDI_PNG: &[u8] = include_bytes!("../assets/icons/app/vivaldi.png");
pub const APP_VLC_PNG: &[u8] = include_bytes!("../assets/icons/app/vlc.png");
pub const APP_VSCODIUM_PNG: &[u8] = include_bytes!("../assets/icons/app/vscodium.png");
pub const APP_WEBCORD_PNG: &[u8] = include_bytes!("../assets/icons/app/webcord.png");
pub const APP_WINE_PNG: &[u8] = include_bytes!("../assets/icons/app/wine.png");
pub const APP_XTERM_PNG: &[u8] = include_bytes!("../assets/icons/app/xterm.png");
pub const APP_YAST_PNG: &[u8] = include_bytes!("../assets/icons/app/yast.png");

/// Filled flower with the T knocked out: crisp at bar sizes (16-20 px)
/// where the thin outline mark smears.
pub const TORX_MARK_SMALL_PNG: &[u8] = include_bytes!("../assets/torx-mark-small.png");

/// torx-apps: Material-style glyph (96×96, white).
pub const PACK_APPS_PNG: &[u8] = include_bytes!("../assets/icons/torx-apps.png");
/// torx-battery: Material-style glyph (96×96, white).
pub const PACK_BATTERY_PNG: &[u8] = include_bytes!("../assets/icons/torx-battery.png");
/// torx-battery-charging: Material-style glyph (96×96, white).
pub const PACK_BATTERY_CHARGING_PNG: &[u8] = include_bytes!("../assets/icons/torx-battery-charging.png");
/// torx-bell: Material-style glyph (96×96, white).
pub const PACK_BELL_PNG: &[u8] = include_bytes!("../assets/icons/torx-bell.png");
/// torx-bluetooth: Material-style glyph (96×96, white).
pub const PACK_BLUETOOTH_PNG: &[u8] = include_bytes!("../assets/icons/torx-bluetooth.png");
/// torx-code: Material-style glyph (96×96, white).
pub const PACK_CODE_PNG: &[u8] = include_bytes!("../assets/icons/torx-code.png");
/// torx-editor: Material-style glyph (96×96, white).
pub const PACK_EDITOR_PNG: &[u8] = include_bytes!("../assets/icons/torx-editor.png");
/// torx-folder: Material-style glyph (96×96, white).
pub const PACK_FOLDER_PNG: &[u8] = include_bytes!("../assets/icons/torx-folder.png");
/// torx-globe: Material-style glyph (96×96, white).
pub const PACK_GLOBE_PNG: &[u8] = include_bytes!("../assets/icons/torx-globe.png");
/// torx-image: Material-style glyph (96×96, white).
pub const PACK_IMAGE_PNG: &[u8] = include_bytes!("../assets/icons/torx-image.png");
/// torx-mail: Material-style glyph (96×96, white).
pub const PACK_MAIL_PNG: &[u8] = include_bytes!("../assets/icons/torx-mail.png");
/// torx-mic: Material-style glyph (96×96, white).
pub const PACK_MIC_PNG: &[u8] = include_bytes!("../assets/icons/torx-mic.png");
/// torx-monitor: Material-style glyph (96×96, white).
pub const PACK_MONITOR_PNG: &[u8] = include_bytes!("../assets/icons/torx-monitor.png");
/// torx-moon: Material-style glyph (96×96, white).
pub const PACK_MOON_PNG: &[u8] = include_bytes!("../assets/icons/torx-moon.png");
/// torx-music: Material-style glyph (96×96, white).
pub const PACK_MUSIC_PNG: &[u8] = include_bytes!("../assets/icons/torx-music.png");
/// torx-power: Material-style glyph (96×96, white).
pub const PACK_POWER_PNG: &[u8] = include_bytes!("../assets/icons/torx-power.png");
/// torx-search: Material-style glyph (96×96, white).
pub const PACK_SEARCH_PNG: &[u8] = include_bytes!("../assets/icons/torx-search.png");
/// torx-settings: Material-style glyph (96×96, white).
pub const PACK_SETTINGS_PNG: &[u8] = include_bytes!("../assets/icons/torx-settings.png");
/// torx-terminal: Material-style glyph (96×96, white).
pub const PACK_TERMINAL_PNG: &[u8] = include_bytes!("../assets/icons/torx-terminal.png");
/// torx-volume: Material-style glyph (96×96, white).
pub const PACK_VOLUME_PNG: &[u8] = include_bytes!("../assets/icons/torx-volume.png");
/// torx-wifi: Material-style glyph (96×96, white).
pub const PACK_WIFI_PNG: &[u8] = include_bytes!("../assets/icons/torx-wifi.png");

/// Look up an embedded asset by icon name. Brand names win over the
/// system icon theme.
pub fn lookup(name: &str) -> Option<&'static [u8]> {
    match name {
        "torx-logo" => Some(TORX_LOGO_PNG),
        "torx-mark" => Some(TORX_MARK_PNG),
        "torx-mark-dim" => Some(TORX_MARK_DIM_PNG),
        "torx-wallpaper" => Some(TORX_WALLPAPER_PNG),
        "torx-mark-small" => Some(TORX_MARK_SMALL_PNG),
        "audacious" => Some(APP_AUDACIOUS_PNG),
        "blender" => Some(APP_BLENDER_PNG),
        "brave-browser" => Some(APP_BRAVE_BROWSER_PNG),
        "btop" => Some(APP_BTOP_PNG),
        "chromium" => Some(APP_CHROMIUM_PNG),
        "chromium-browser" => Some(APP_CHROMIUM_BROWSER_PNG),
        "clementine" => Some(APP_CLEMENTINE_PNG),
        "code" => Some(APP_CODE_PNG),
        "com.obsproject.Studio" => Some(APP_COM_OBSPROJECT_STUDIO_PNG),
        "com.spotify.Client" => Some(APP_COM_SPOTIFY_CLIENT_PNG),
        "deluge" => Some(APP_DELUGE_PNG),
        "discord" => Some(APP_DISCORD_PNG),
        "eog" => Some(APP_EOG_PNG),
        "evince" => Some(APP_EVINCE_PNG),
        "file-roller" => Some(APP_FILE_ROLLER_PNG),
        "firefox" => Some(APP_FIREFOX_PNG),
        "firefox-esr" => Some(APP_FIREFOX_ESR_PNG),
        "flameshot" => Some(APP_FLAMESHOT_PNG),
        "gedit" => Some(APP_GEDIT_PNG),
        "gimp" => Some(APP_GIMP_PNG),
        "gnome-control-center" => Some(APP_GNOME_CONTROL_CENTER_PNG),
        "gnome-terminal" => Some(APP_GNOME_TERMINAL_PNG),
        "google-chrome" => Some(APP_GOOGLE_CHROME_PNG),
        "gvim" => Some(APP_GVIM_PNG),
        "gwenview" => Some(APP_GWENVIEW_PNG),
        "htop" => Some(APP_HTOP_PNG),
        "inkscape" => Some(APP_INKSCAPE_PNG),
        "java" => Some(APP_JAVA_PNG),
        "kate" => Some(APP_KATE_PNG),
        "kcalc" => Some(APP_KCALC_PNG),
        "keepassxc" => Some(APP_KEEPASSXC_PNG),
        "kitty" => Some(APP_KITTY_PNG),
        "konsole" => Some(APP_KONSOLE_PNG),
        "krita" => Some(APP_KRITA_PNG),
        "kwrite" => Some(APP_KWRITE_PNG),
        "libreoffice" => Some(APP_LIBREOFFICE_PNG),
        "libreoffice-calc" => Some(APP_LIBREOFFICE_CALC_PNG),
        "libreoffice-draw" => Some(APP_LIBREOFFICE_DRAW_PNG),
        "libreoffice-impress" => Some(APP_LIBREOFFICE_IMPRESS_PNG),
        "libreoffice-startcenter" => Some(APP_LIBREOFFICE_STARTCENTER_PNG),
        "libreoffice-writer" => Some(APP_LIBREOFFICE_WRITER_PNG),
        "lutris" => Some(APP_LUTRIS_PNG),
        "microsoft-edge" => Some(APP_MICROSOFT_EDGE_PNG),
        "mpv" => Some(APP_MPV_PNG),
        "nautilus" => Some(APP_NAUTILUS_PNG),
        "nemo" => Some(APP_NEMO_PNG),
        "obs" => Some(APP_OBS_PNG),
        "okular" => Some(APP_OKULAR_PNG),
        "opera" => Some(APP_OPERA_PNG),
        "org.chromium.Chromium" => Some(APP_ORG_CHROMIUM_CHROMIUM_PNG),
        "org.gnome.Calculator" => Some(APP_ORG_GNOME_CALCULATOR_PNG),
        "org.gnome.Evince" => Some(APP_ORG_GNOME_EVINCE_PNG),
        "org.gnome.FileRoller" => Some(APP_ORG_GNOME_FILEROLLER_PNG),
        "org.gnome.Loupe" => Some(APP_ORG_GNOME_LOUPE_PNG),
        "org.gnome.Nautilus" => Some(APP_ORG_GNOME_NAUTILUS_PNG),
        "org.gnome.Settings" => Some(APP_ORG_GNOME_SETTINGS_PNG),
        "org.gnome.Snapshot" => Some(APP_ORG_GNOME_SNAPSHOT_PNG),
        "org.gnome.Software" => Some(APP_ORG_GNOME_SOFTWARE_PNG),
        "org.gnome.SystemMonitor" => Some(APP_ORG_GNOME_SYSTEMMONITOR_PNG),
        "org.gnome.Terminal" => Some(APP_ORG_GNOME_TERMINAL_PNG),
        "org.gnome.TextEditor" => Some(APP_ORG_GNOME_TEXTEDITOR_PNG),
        "org.kde.ark" => Some(APP_ORG_KDE_ARK_PNG),
        "org.kde.dolphin" => Some(APP_ORG_KDE_DOLPHIN_PNG),
        "org.kde.gwenview" => Some(APP_ORG_KDE_GWENVIEW_PNG),
        "org.kde.kate" => Some(APP_ORG_KDE_KATE_PNG),
        "org.kde.kcalc" => Some(APP_ORG_KDE_KCALC_PNG),
        "org.kde.konsole" => Some(APP_ORG_KDE_KONSOLE_PNG),
        "org.kde.krita" => Some(APP_ORG_KDE_KRITA_PNG),
        "org.kde.kwrite" => Some(APP_ORG_KDE_KWRITE_PNG),
        "org.kde.okular" => Some(APP_ORG_KDE_OKULAR_PNG),
        "org.keepassxc.KeePassXC" => Some(APP_ORG_KEEPASSXC_KEEPASSXC_PNG),
        "org.mozilla.Thunderbird" => Some(APP_ORG_MOZILLA_THUNDERBIRD_PNG),
        "org.qbittorrent.qBittorrent" => Some(APP_ORG_QBITTORRENT_QBITTORRENT_PNG),
        "org.signal.Signal" => Some(APP_ORG_SIGNAL_SIGNAL_PNG),
        "org.telegram.desktop" => Some(APP_ORG_TELEGRAM_DESKTOP_PNG),
        "org.videolan.VLC" => Some(APP_ORG_VIDEOLAN_VLC_PNG),
        "pidgin" => Some(APP_PIDGIN_PNG),
        "plasma" => Some(APP_PLASMA_PNG),
        "qbittorrent" => Some(APP_QBITTORRENT_PNG),
        "rhythmbox" => Some(APP_RHYTHMBOX_PNG),
        "slack" => Some(APP_SLACK_PNG),
        "spotify" => Some(APP_SPOTIFY_PNG),
        "steam" => Some(APP_STEAM_PNG),
        "strawberry" => Some(APP_STRAWBERRY_PNG),
        "sublime-text" => Some(APP_SUBLIME_TEXT_PNG),
        "systemsettings" => Some(APP_SYSTEMSETTINGS_PNG),
        "telegram" => Some(APP_TELEGRAM_PNG),
        "thunar" => Some(APP_THUNAR_PNG),
        "thunderbird" => Some(APP_THUNDERBIRD_PNG),
        "tilix" => Some(APP_TILIX_PNG),
        "transmission" => Some(APP_TRANSMISSION_PNG),
        "us.zoom.Zoom" => Some(APP_US_ZOOM_ZOOM_PNG),
        "virtualbox" => Some(APP_VIRTUALBOX_PNG),
        "vivaldi" => Some(APP_VIVALDI_PNG),
        "vlc" => Some(APP_VLC_PNG),
        "vscodium" => Some(APP_VSCODIUM_PNG),
        "webcord" => Some(APP_WEBCORD_PNG),
        "wine" => Some(APP_WINE_PNG),
        "xterm" => Some(APP_XTERM_PNG),
        "yast" => Some(APP_YAST_PNG),
        "torx-apps" => Some(PACK_APPS_PNG),
        "torx-battery" => Some(PACK_BATTERY_PNG),
        "torx-battery-charging" => Some(PACK_BATTERY_CHARGING_PNG),
        "torx-bell" => Some(PACK_BELL_PNG),
        "torx-bluetooth" => Some(PACK_BLUETOOTH_PNG),
        "torx-code" => Some(PACK_CODE_PNG),
        "torx-editor" => Some(PACK_EDITOR_PNG),
        "torx-folder" => Some(PACK_FOLDER_PNG),
        "torx-globe" => Some(PACK_GLOBE_PNG),
        "torx-image" => Some(PACK_IMAGE_PNG),
        "torx-mail" => Some(PACK_MAIL_PNG),
        "torx-mic" => Some(PACK_MIC_PNG),
        "torx-monitor" => Some(PACK_MONITOR_PNG),
        "torx-moon" => Some(PACK_MOON_PNG),
        "torx-music" => Some(PACK_MUSIC_PNG),
        "torx-power" => Some(PACK_POWER_PNG),
        "torx-search" => Some(PACK_SEARCH_PNG),
        "torx-settings" => Some(PACK_SETTINGS_PNG),
        "torx-terminal" => Some(PACK_TERMINAL_PNG),
        "torx-volume" => Some(PACK_VOLUME_PNG),
        "torx-wifi" => Some(PACK_WIFI_PNG),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_assets_are_embedded() {
        assert!(lookup("torx-logo").unwrap().len() > 1000);
        assert!(lookup("torx-mark").is_some());
        assert!(lookup("torx-mark-dim").is_some());
        // App icons from the Papirus set are embedded in the binary.
        assert!(lookup("firefox").is_some());
        // PNG magic.
        assert_eq!(&lookup("torx-logo").unwrap()[..4], &[0x89, b'P', b'N', b'G']);
    }
}
