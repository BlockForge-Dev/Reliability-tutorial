pub fn log_event(component: &str, event: &str, details: impl AsRef<str>) {
 println!("[{component}] {event} {}", details.as_ref());
}