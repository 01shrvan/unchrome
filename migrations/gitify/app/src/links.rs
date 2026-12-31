use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::model::{Account, Notification};

pub const PROJECT: &str = "https://github.com/01shrvan/unchrome";

pub fn shareable(notification: &Notification, account: &Account) -> String {
    account.url(&format!(
        "{}/{}",
        notification.repository, notification.path
    ))
}

pub fn to_open(notification: &Notification, account: &Account) -> String {
    let thread = format!(
        "018:NotificationThread{}:{}",
        notification.id, account.user_id
    );
    let referrer = STANDARD
        .encode(thread)
        .replace('+', "%2B")
        .replace('/', "%2F")
        .replace('=', "%3D");
    format!(
        "{}?notification_referrer_id={referrer}",
        shareable(notification, account)
    )
}
