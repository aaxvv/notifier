use windows::{core::*, Data::Xml::Dom::{IXmlNode, XmlElement}, Foundation::TypedEventHandler, UI::Notifications};

pub struct ToastNotification<'a> {
    application_id: &'a str,
    title: &'a str,
    content: &'a str,
    long: bool,
    activation_callback: Option<Box<dyn FnMut() + Send>>
}

impl<'a> ToastNotification<'a> {
    pub fn new() -> Self {
        Self {
            application_id: core::env!("CARGO_PKG_NAME"),
            title: "",
            content: "",
            long: false,
            activation_callback: None
        }
    }

    pub fn application_id(self, application_id: &'a str) -> Self {
        Self {
            application_id,
            ..self
        }
    }

    pub fn title(self, title: &'a str) -> Self {
        Self {
            title,
            ..self
        }
    }

    pub fn content(self, content: &'a str) -> Self {
        Self {
            content,
            ..self
        }
    }

    pub fn long(self) -> Self {
        Self {
            long: true,
            ..self
        }
    }
    
    pub fn activation_callback(self, callback: Box<dyn FnMut() + Send>) -> Self {
        Self {
            activation_callback: Some(callback),
            ..self
        }
    }

    pub fn show(mut self) {
        let title_h = HSTRING::from(self.title);
        let content_h = HSTRING::from(self.content);
        let application_h = HSTRING::from(self.application_id);
    
        // See https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/root-elements for XML schema
        let notification_xml = Notifications::ToastNotificationManager::GetTemplateContent(Notifications::ToastTemplateType::ToastText02).unwrap();
        
        let text_elements = notification_xml.GetElementsByTagName(h!("text")).unwrap();
        
        let title_node = notification_xml.CreateTextNode(&title_h).unwrap().cast::<IXmlNode>().unwrap();
        text_elements.Item(0).unwrap().AppendChild(&title_node).unwrap();
        
        let content_node = notification_xml.CreateTextNode(&content_h).unwrap().cast::<IXmlNode>().unwrap();
        text_elements.Item(1).unwrap().AppendChild(&content_node).unwrap();
        
        let root_element = notification_xml.SelectSingleNode(h!("/toast")).unwrap().cast::<XmlElement>().unwrap();
        let duration = if self.long { "long" } else { "short" };
        root_element.SetAttribute(h!("duration"), &HSTRING::from(duration)).unwrap();
        
        // Class Docs: https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification?view=winrt-22621
        let toast = Notifications::ToastNotification::CreateToastNotification(&notification_xml).expect("Failed to create notification.");
        
        if let Some(mut callback) = self.activation_callback.take() {
            let activation_handler = TypedEventHandler::new(move |_sender, _result| {
                callback();
                Ok(())
            });
            toast.Activated(&activation_handler).unwrap();
        }
        
        let manager = Notifications::ToastNotificationManager::CreateToastNotifierWithId(&application_h).expect("Failed to create Manager.");
        manager.Show(&toast).unwrap();
    }
}

impl<'a> Default for ToastNotification<'a> {
    fn default() -> Self {
        Self::new()
    }
}

// let utc_secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
// let date = DateTime { UniversalTime: (utc_secs + 5) as i64};
// toast.SetExpirationTime(date.into());

// let activation_handler = TypedEventHandler::new(|sender, result| {
//         show_message_box("Clicked", "Content", WindowsAndMessaging::MB_ICONASTERISK | WindowsAndMessaging::MB_OK);
//         Ok(())
//     });
// toast.Activated(&activation_handler).unwrap();
