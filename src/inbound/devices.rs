use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct DeviceSizeInfo {
	pub rows: u8,
	pub columns: u8,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DeviceInfo {
	pub id: String,
	pub name: String,
	pub size: DeviceSizeInfo,
	pub r#type: u8,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(non_snake_case)]
pub struct DeviceDidConnectEvent {
	pub device: String,
	pub deviceInfo: DeviceInfo,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DeviceDidDisconnectEvent {
	pub device: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SetImageEvent {
	pub device: String,
	pub controller: Option<String>,
	pub position: Option<u8>,
	pub image: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BatchImageItem {
	pub controller: Option<String>,
	pub position: Option<u8>,
	pub image: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SetImagesEvent {
	pub device: String,
	pub images: Vec<BatchImageItem>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SetBrightnessEvent {
	pub device: String,
	pub brightness: u8,
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn deserialises_set_images_event() {
		let json = r#"{
			"device": "dev-1",
			"images": [
				{ "controller": "Keypad", "position": 0, "image": "data:image/jpeg;base64,AAAA" },
				{ "controller": "Encoder", "position": 1, "image": null }
			]
		}"#;
		let event: SetImagesEvent = serde_json::from_str(json).unwrap();
		assert_eq!(event.device, "dev-1");
		assert_eq!(event.images.len(), 2);
		assert_eq!(event.images[0].controller.as_deref(), Some("Keypad"));
		assert_eq!(event.images[0].position, Some(0));
		assert!(event.images[1].image.is_none());
	}
}
