use askama::{Error, Template};
use tracing::{error, info};

#[derive(Template, Debug)]
#[template(path = "email.html")]
pub struct EmailTemplate<'a> {
    pub title: &'a str,
    pub message: &'a str,
    pub button: &'a str,
    pub link: String,
}

pub fn render_email(data: &EmailTemplate) -> Result<String, Error> {
    info!("📧 Rendering email template: {:?}", data);

    match data.render() {
        Ok(result) => {
            info!("✅ Successfully rendered email template.");
            Ok(result)
        }
        Err(e) => {
            error!("❌ Failed to render email template: {}", e);
            Err(e)
        }
    }
}
