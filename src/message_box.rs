use clap::ValueEnum;
use windows::{core::*, Win32::UI::{Shell, WindowsAndMessaging::{self, MESSAGEBOX_STYLE}}};

#[derive(Debug, Default, Clone, Copy, ValueEnum)]
pub enum MessageBoxIcon {
    #[default] None,
    // Asterisk,
    Error,
    #[value(alias="warning")]
    Exclamation,
    // Hand,
    #[value(alias="info")]
    Information,
    // Question,
    // Stop,
    // Warning,
}

impl MessageBoxIcon {
    pub(self) fn to_native(&self) -> MESSAGEBOX_STYLE {
        match self {
            MessageBoxIcon::None => MESSAGEBOX_STYLE(0),
            // MessageBoxIcon::Asterisk => WindowsAndMessaging::MB_ICONASTERISK,
            MessageBoxIcon::Error => WindowsAndMessaging::MB_ICONERROR,
            MessageBoxIcon::Exclamation => WindowsAndMessaging::MB_ICONEXCLAMATION,
            // MessageBoxIcon::Hand => WindowsAndMessaging::MB_ICONHAND,
            MessageBoxIcon::Information => WindowsAndMessaging::MB_ICONINFORMATION,
            // MessageBoxIcon::Question => WindowsAndMessaging::MB_ICONQUESTION,
            // MessageBoxIcon::Stop => WindowsAndMessaging::MB_ICONSTOP,
            // MessageBoxIcon::Warning => WindowsAndMessaging::MB_ICONWARNING,
            
        }
    }
}

#[derive(Debug, Default, Clone, Copy, ValueEnum)]
pub enum MessageBoxButtons {
    AbortRetryIgnore,
    CancelTryContinue,
    #[default] Ok,
    OkCancel,
    RetryCancel,
    YesNo,
    YesNoCancel,
}

impl MessageBoxButtons {
    pub(self) fn to_native(&self) -> MESSAGEBOX_STYLE {
        match self {
            MessageBoxButtons::AbortRetryIgnore => WindowsAndMessaging::MB_ABORTRETRYIGNORE,
            MessageBoxButtons::CancelTryContinue => WindowsAndMessaging::MB_CANCELTRYCONTINUE,
            MessageBoxButtons::Ok => WindowsAndMessaging::MB_OK,
            MessageBoxButtons::OkCancel => WindowsAndMessaging::MB_OKCANCEL,
            MessageBoxButtons::RetryCancel => WindowsAndMessaging::MB_RETRYCANCEL,
            MessageBoxButtons::YesNo => WindowsAndMessaging::MB_YESNO,
            MessageBoxButtons::YesNoCancel => WindowsAndMessaging::MB_YESNOCANCEL,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MessageBoxResult {
    Ok,
    Cancel,
    Abort,
    Retry,
    Ignore,
    Yes,
    No,
    TryAgain,
    Continue
}

impl From<i32> for MessageBoxResult {
    fn from(value: i32) -> Self {
        match value {
            1 => MessageBoxResult::Ok,
            2 => MessageBoxResult::Cancel,
            3 => MessageBoxResult::Abort,
            4 => MessageBoxResult::Retry,
            5 => MessageBoxResult::Ignore,
            6 => MessageBoxResult::Yes,
            7 => MessageBoxResult::No,
            10 => MessageBoxResult::TryAgain,
            11 => MessageBoxResult::Continue,
            _ => panic!("Unexpected message box result")
        }
    }
}

pub struct MessageBox<'a> {
    title: &'a str,
    content: &'a str,
    icon: MessageBoxIcon,
    buttons: MessageBoxButtons
}

impl<'a> MessageBox<'a> {
    pub fn new(title: &'a str, content: &'a str) -> Self {
        Self {
            title,
            content,
            icon: MessageBoxIcon::default(),
            buttons: MessageBoxButtons::default()
        }
    }

    pub fn icon(self, icon: MessageBoxIcon) -> Self {
        Self {
            icon,
            ..self
        }
    }

    pub fn buttons(self, buttons: MessageBoxButtons) -> Self {
        Self {
            buttons,
            ..self
        }
    }

    pub fn show(self) -> MessageBoxResult {
        let title_h = HSTRING::from(self.title);
        let content_h = HSTRING::from(self.content);
        let style = self.icon.to_native() | self.buttons.to_native() | WindowsAndMessaging::MB_SETFOREGROUND;

        unsafe {
            let res = Shell::ShellMessageBoxW(None, None, &content_h, &title_h, style);
            MessageBoxResult::from(res)
        }
    }
}