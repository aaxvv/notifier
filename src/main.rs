// #![cfg_attr(
//     not(debug_assertions),
//     windows_subsystem = "windows"
//   )]

use std::process::ExitCode;

use notifier::toast_notification::*;
use notifier::message_box::*;
use clap::{Parser, Args, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "notify")]
#[command(about = "Trigger message boxes or toast notifications", long_about = None)]
struct Command {
    #[command(subcommand)]
    command: SubCommands
}

#[derive(Debug, Subcommand)]
enum SubCommands {
    /// Show a message box with optional icons and buttons
    MessageBox(MessageBoxArgs),
    /// Show a toast notification
    Toast(ToastArgs)
}

#[derive(Debug, Args)]
struct MessageBoxArgs {
    /// The title of the message box window
    title: String,
    /// Lines of text content for the message box
    content: Vec<String>,
    /// The (optional) icon displayed next to the text content
    #[arg(short, long, default_value="none")]
    icon: Option<MessageBoxIcon>,
    /// The buttons shown at the bottom of the message box window
    #[arg(short, long, default_value="ok")]
    buttons: Option<MessageBoxButtons>
}

#[derive(Debug, Args)]
struct ToastArgs {
    /// Lines of text content for the toast. Without a title up to six lines can be displayed. With a title only an additional four
    content: Vec<String>,
    /// The title of the toast
    #[arg(short, long)]
    title: Option<String>,
    /// The name of the source application. This is displayed in the header of the toast
    #[arg(short, long, visible_alias="appid")]
    application_id: Option<String>,
}

fn main() -> ExitCode { 
    let args = Command::parse();

    match args.command {
        SubCommands::MessageBox(args) => {
            let content_lines = args.content.join("\n");
            let mut mb = MessageBox::new(&args.title, &content_lines);
            if let Some(icon) = args.icon {
                mb = mb.icon(icon);
            }

            if let Some(buttons) = args.buttons {
                mb = mb.buttons(buttons);
            }

            let result = mb.show();

            use MessageBoxResult as Res;
            match result {
                Res::Ok | Res::Retry | Res::Yes | Res::TryAgain => ExitCode::SUCCESS,
                Res::Cancel | Res::Abort | Res::No => ExitCode::FAILURE,
                Res::Ignore | Res::Continue => ExitCode::from(2),
            }
        },
        SubCommands::Toast(args) => {
            let mut toast = ToastNotification::new();

            let application_id_ref = args.application_id.as_deref();
            let title_ref = args.title.as_deref();
            let content = args.content.join("\n");

            if let Some(application_id) = application_id_ref {
                toast = toast.application_id(application_id);
            }

            if let Some(title) = title_ref {
                toast = toast.title(title);
            }

            if !content.is_empty() {
                toast = toast.content(&content);
            }

            toast.show();
            ExitCode::SUCCESS
        },
    }
}


