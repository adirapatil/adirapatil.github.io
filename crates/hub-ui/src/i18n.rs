use mini_games_core::{Locale, LocalizedText};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextKey {
    BrandName,
    SkipToContent,
    NavAriaLabel,
    DashboardPageTitle,
    GamePageTitleSuffix,
    LangToggleLabel,
    LangToggleAriaLabel,
    LangSwitchedAnnouncement,
    RendererWebgpu,
    RendererChecking,
    RendererUnavailable,
    RendererStatusAriaLabel,
    WebgpuUnavailableTitle,
    WebgpuUnavailableBody,
    RetryWebgpu,
    HeroEyebrow,
    HeroTitle,
    HeroSubtitle,
    PillZeroServer,
    PillNoLogin,
    PillNeverDie,
    PillSignedScore,
    GamesSectionTitle,
    PlayNow,
    BestScoreLabel,
    PlaysLabel,
    ModesAvailableLabel,
    NonLethalBadge,
    FooterNote,
    BackToDashboard,
    BackButtonAriaLabel,
    PauseMenuButton,
    PauseMenuAriaLabel,
    ResumeGame,
    RestartRound,
    SoundOn,
    SoundOff,
    SoundToggleAriaLabel,
    HelpRules,
    HelpButtonAriaLabel,
    GameOptionsTitle,
    SelectModeTitle,
    StartGame,
    CloseDialog,
    CloseDialogAriaLabel,
    ScoreLabel,
    BestLabel,
    ControlsHintTitle,
    DesktopControlsHint,
    PausedDialogTitle,
    PausedDialogSubtitle,
    RulesDialogTitle,
    RoundSummaryTitle,
    PlayAgain,
    GameStartedAnnouncement,
    GamePausedAnnouncement,
    GameResumedAnnouncement,
    GameRestartedAnnouncement,
    SoundMutedAnnouncement,
    SoundUnmutedAnnouncement,
    PositiveMilestoneAnnouncement,
    NegativeScoreAnnouncement,
    CanvasAriaLabelTemplate,
    HudLandmarkAriaLabel,
    HudMetricsRegionLabel,
    GameStageAriaLabel,
}

impl TextKey {
    pub const ALL: [TextKey; 66] = [
        TextKey::BrandName,
        TextKey::SkipToContent,
        TextKey::NavAriaLabel,
        TextKey::DashboardPageTitle,
        TextKey::GamePageTitleSuffix,
        TextKey::LangToggleLabel,
        TextKey::LangToggleAriaLabel,
        TextKey::LangSwitchedAnnouncement,
        TextKey::RendererWebgpu,
        TextKey::RendererChecking,
        TextKey::RendererUnavailable,
        TextKey::RendererStatusAriaLabel,
        TextKey::WebgpuUnavailableTitle,
        TextKey::WebgpuUnavailableBody,
        TextKey::RetryWebgpu,
        TextKey::HeroEyebrow,
        TextKey::HeroTitle,
        TextKey::HeroSubtitle,
        TextKey::PillZeroServer,
        TextKey::PillNoLogin,
        TextKey::PillNeverDie,
        TextKey::PillSignedScore,
        TextKey::GamesSectionTitle,
        TextKey::PlayNow,
        TextKey::BestScoreLabel,
        TextKey::PlaysLabel,
        TextKey::ModesAvailableLabel,
        TextKey::NonLethalBadge,
        TextKey::FooterNote,
        TextKey::BackToDashboard,
        TextKey::BackButtonAriaLabel,
        TextKey::PauseMenuButton,
        TextKey::PauseMenuAriaLabel,
        TextKey::ResumeGame,
        TextKey::RestartRound,
        TextKey::SoundOn,
        TextKey::SoundOff,
        TextKey::SoundToggleAriaLabel,
        TextKey::HelpRules,
        TextKey::HelpButtonAriaLabel,
        TextKey::GameOptionsTitle,
        TextKey::SelectModeTitle,
        TextKey::StartGame,
        TextKey::CloseDialog,
        TextKey::CloseDialogAriaLabel,
        TextKey::ScoreLabel,
        TextKey::BestLabel,
        TextKey::ControlsHintTitle,
        TextKey::DesktopControlsHint,
        TextKey::PausedDialogTitle,
        TextKey::PausedDialogSubtitle,
        TextKey::RulesDialogTitle,
        TextKey::RoundSummaryTitle,
        TextKey::PlayAgain,
        TextKey::GameStartedAnnouncement,
        TextKey::GamePausedAnnouncement,
        TextKey::GameResumedAnnouncement,
        TextKey::GameRestartedAnnouncement,
        TextKey::SoundMutedAnnouncement,
        TextKey::SoundUnmutedAnnouncement,
        TextKey::PositiveMilestoneAnnouncement,
        TextKey::NegativeScoreAnnouncement,
        TextKey::CanvasAriaLabelTemplate,
        TextKey::HudLandmarkAriaLabel,
        TextKey::HudMetricsRegionLabel,
        TextKey::GameStageAriaLabel,
    ];
}

pub const fn entry(key: TextKey) -> LocalizedText {
    match key {
        TextKey::BrandName => LocalizedText::new("WebGPU Arcade", "वेबजीपीयू आर्केड"),
        TextKey::SkipToContent => {
            LocalizedText::new("Skip to main content", "मुख्य सामग्री पर जाएँ")
        }
        TextKey::NavAriaLabel => LocalizedText::new("Primary", "प्राथमिक"),
        TextKey::DashboardPageTitle => LocalizedText::new(
            "WebGPU Arcade — Play Without Limits",
            "वेबजीपीयू आर्केड — बिना रुके खेलें",
        ),
        TextKey::GamePageTitleSuffix => {
            LocalizedText::new("WebGPU Arcade", "वेबजीपीयू आर्केड")
        }
        TextKey::LangToggleLabel => LocalizedText::new("हिंदी", "English"),
        TextKey::LangToggleAriaLabel => LocalizedText::new(
            "हिंदी — Switch language to Hindi",
            "English — भाषा अंग्रेजी में बदलें",
        ),
        TextKey::LangSwitchedAnnouncement => LocalizedText::new(
            "Language switched to English.",
            "भाषा हिन्दी में बदल दी गई है।",
        ),
        TextKey::RendererWebgpu => LocalizedText::new("WebGPU", "वेबजीपीयू"),
        TextKey::RendererChecking => LocalizedText::new("Checking...", "जाँच हो रही है..."),
        TextKey::RendererUnavailable => {
            LocalizedText::new("WebGPU Unavailable", "वेबजीपीयू अनुपलब्ध")
        }
        TextKey::RendererStatusAriaLabel => {
            LocalizedText::new("Active graphics renderer", "सक्रिय ग्राफ़िक्स रेंडरर")
        }
        TextKey::WebgpuUnavailableTitle => {
            LocalizedText::new("WebGPU Graphics Required", "वेबजीपीयू ग्राफ़िक्स आवश्यक है")
        }
        TextKey::WebgpuUnavailableBody => LocalizedText::new(
            "This arcade renders strictly with WebGPU and does not fall back to 2D or WebGL. Ensure hardware acceleration and WebGPU are enabled in your browser or WebView.",
            "यह आर्केड केवल वेबजीपीयू (WebGPU) पर चलता है और 2D या WebGL फ़ॉलबैक का उपयोग नहीं करता। कृपया अपने ब्राउज़र या वेबव्यू में WebGPU और हार्डवेयर एक्सेलरेशन चालू करें।",
        ),
        TextKey::RetryWebgpu => LocalizedText::new("Retry WebGPU", "फिर से जाँचें"),
        TextKey::HeroEyebrow => {
            LocalizedText::new("100% Client-Side • Instant Play", "100% ब्राउज़र में • तुरंत खेलें")
        }
        TextKey::HeroTitle => LocalizedText::new(
            "Play Pure WebGPU Arcade Games — Never Die, Always Score",
            "वेबजीपीयू आर्केड खेलें — कभी हार नहीं, लगातार स्कोर",
        ),
        TextKey::HeroSubtitle => LocalizedText::new(
            "Zero servers, zero logins, zero player forms. Explore three fast, tactile worlds where points climb positive and hazards dip negative without ending your run.",
            "कोई सर्वर नहीं, कोई लॉगिन नहीं, कोई नाम फ़ॉर्म नहीं। तीन शानदार दुनिया में खेलें जहाँ लक्ष्य से अंक बढ़ते (+ve) हैं और ख़तरों से घटते (-ve) हैं, पर खेल कभी नहीं रुकता।",
        ),
        TextKey::PillZeroServer => LocalizedText::new("Zero-Server", "बिना सर्वर"),
        TextKey::PillNoLogin => LocalizedText::new("No Login", "बिना लॉगिन"),
        TextKey::PillNeverDie => LocalizedText::new("Never Die", "कभी न हारें"),
        TextKey::PillSignedScore => LocalizedText::new("+ve / -ve Score", "+ve / -ve स्कोर"),
        TextKey::GamesSectionTitle => LocalizedText::new("Select a Game", "खेल चुनें"),
        TextKey::PlayNow => LocalizedText::new("Play Game", "अभी खेलें"),
        TextKey::BestScoreLabel => LocalizedText::new("Best", "सर्वश्रेष्ठ"),
        TextKey::PlaysLabel => LocalizedText::new("Plays", "खेल"),
        TextKey::ModesAvailableLabel => LocalizedText::new("Modes", "मोड"),
        TextKey::NonLethalBadge => LocalizedText::new("Non-Lethal", "नॉन-लीथल"),
        TextKey::FooterNote => LocalizedText::new(
            "WebGPU Arcade runs locally in your browser with zero tracking or servers.",
            "वेबजीपीयू आर्केड बिना किसी सर्वर या ट्रैकिंग के आपके डिवाइस पर चलता है।",
        ),
        TextKey::BackToDashboard => LocalizedText::new("Games", "सभी खेल"),
        TextKey::BackButtonAriaLabel => {
            LocalizedText::new("Games — Back to dashboard", "सभी खेल — डैशबोर्ड पर वापस जाएँ")
        }
        TextKey::PauseMenuButton => LocalizedText::new("Menu", "मेनू"),
        TextKey::PauseMenuAriaLabel => {
            LocalizedText::new("Menu — Open game menu and pause", "मेनू — खेल रोकें और विकल्प देखें")
        }
        TextKey::ResumeGame => LocalizedText::new("Resume", "जारी रखें"),
        TextKey::RestartRound => LocalizedText::new("Restart", "फिर से शुरू करें"),
        TextKey::SoundOn => LocalizedText::new("Sound On", "आवाज़ चालू"),
        TextKey::SoundOff => LocalizedText::new("Muted", "आवाज़ बंद"),
        TextKey::SoundToggleAriaLabel => {
            LocalizedText::new("Toggle sound effects", "ध्वनि प्रभाव चालू या बंद करें")
        }
        TextKey::HelpRules => LocalizedText::new("Rules", "नियम"),
        TextKey::HelpButtonAriaLabel => {
            LocalizedText::new("Open game rules and controls", "खेल के नियम और नियंत्रण देखें")
        }
        TextKey::GameOptionsTitle => LocalizedText::new("Game Options", "खेल विकल्प"),
        TextKey::SelectModeTitle => LocalizedText::new("Choose Mode", "मोड चुनें"),
        TextKey::StartGame => LocalizedText::new("Start Playing", "खेल शुरू करें"),
        TextKey::CloseDialog => LocalizedText::new("Close", "बंद करें"),
        TextKey::CloseDialogAriaLabel => LocalizedText::new("Close dialog", "संवाद बंद करें"),
        TextKey::ScoreLabel => LocalizedText::new("Score", "स्कोर"),
        TextKey::BestLabel => LocalizedText::new("Best", "सर्वश्रेष्ठ"),
        TextKey::ControlsHintTitle => LocalizedText::new("Controls", "नियंत्रण"),
        TextKey::DesktopControlsHint => LocalizedText::new(
            "WASD / Arrows / Drag • Space = Action • Esc = Pause",
            "WASD / तीर / ड्रैग • Space = एक्शन • Esc = मेनू",
        ),
        TextKey::PausedDialogTitle => LocalizedText::new("Game Paused", "खेल रुका हुआ है"),
        TextKey::PausedDialogSubtitle => LocalizedText::new(
            "Adjust options, switch language, or jump right back in.",
            "विकल्प बदलें, भाषा चुनें, या तुरंत खेल जारी रखें।",
        ),
        TextKey::RulesDialogTitle => LocalizedText::new("How to Play", "कैसे खेलें"),
        TextKey::RoundSummaryTitle => LocalizedText::new("Run Complete", "दौर पूरा हुआ"),
        TextKey::PlayAgain => LocalizedText::new("Play Again", "फिर खेलें"),
        TextKey::GameStartedAnnouncement => {
            LocalizedText::new("{game} started.", "{game} शुरू हो गया।")
        }
        TextKey::GamePausedAnnouncement => {
            LocalizedText::new("Game paused.", "खेल रोक दिया गया है।")
        }
        TextKey::GameResumedAnnouncement => {
            LocalizedText::new("Game resumed.", "खेल फिर से जारी है।")
        }
        TextKey::GameRestartedAnnouncement => {
            LocalizedText::new("{game} restarted.", "{game} फिर से शुरू हुआ।")
        }
        TextKey::SoundMutedAnnouncement => {
            LocalizedText::new("Sound muted.", "आवाज़ बंद कर दी गई है।")
        }
        TextKey::SoundUnmutedAnnouncement => {
            LocalizedText::new("Sound enabled.", "आवाज़ चालू कर दी गई है।")
        }
        TextKey::PositiveMilestoneAnnouncement => LocalizedText::new(
            "Score increased to {score}.",
            "स्कोर बढ़कर {score} हो गया।",
        ),
        TextKey::NegativeScoreAnnouncement => LocalizedText::new(
            "Hazard hit. Score is now {score}. Keep playing.",
            "ख़तरे से टकराए। वर्तमान स्कोर {score} है, खेल जारी रखें।",
        ),
        TextKey::CanvasAriaLabelTemplate => LocalizedText::new(
            "{game} interactive playfield. Current score {score}.",
            "{game} इंटरैक्टिव खेल मैदान। वर्तमान स्कोर {score}।",
        ),
        TextKey::HudLandmarkAriaLabel => {
            LocalizedText::new("Game controls and score", "खेल नियंत्रण और स्कोर")
        }
        TextKey::HudMetricsRegionLabel => {
            LocalizedText::new("Game metrics", "खेल के आँकड़े")
        }
        TextKey::GameStageAriaLabel => {
            LocalizedText::new("Interactive game stage", "इंटरैक्टिव खेल मंच")
        }
    }
}

pub const fn t(key: TextKey, locale: Locale) -> &'static str {
    entry(key).pick(locale)
}

pub const fn pick_localized(text: LocalizedText, locale: Locale) -> &'static str {
    text.pick(locale)
}

pub fn format_template(key: TextKey, params: &[(&str, &str)], locale: Locale) -> String {
    let mut out = t(key, locale).to_string();
    for (k, v) in params {
        let placeholder = format!("{{{k}}}");
        out = out.replace(&placeholder, v);
    }
    out
}

pub fn format_grouped_abs(abs_val: u64) -> String {
    let digits = abs_val.to_string();
    let len = digits.len();
    if len <= 3 {
        return digits;
    }
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn format_signed_score(score: i32) -> String {
    if score == 0 {
        return "0".to_string();
    }
    let abs_str = format_grouped_abs(i64::from(score).unsigned_abs());
    if score > 0 {
        format!("+{abs_str}")
    } else {
        format!("-{abs_str}")
    }
}

pub fn format_play_count(count: u32) -> String {
    format_grouped_abs(u64::from(count))
}
