use adw::prelude::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const WEBSITE: &str = "https://github.com/Night5449791/Soberium";

pub fn show_about(parent: &impl IsA<gtk::Widget>) {
    let dialog = adw::AboutDialog::builder()
        .application_name("Soberium")
        .application_icon(crate::APP_ID)
        .developer_name("Soberium contributors")
        .version(VERSION)
        .website(WEBSITE)
        .license_type(gtk::License::Gpl30)
        .comments("A launcher for Roblox on Linux with Cordial and Quadra backends.")
        .build();
    dialog.present(Some(parent));
}
