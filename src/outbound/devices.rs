use super::{OutboundEventManager, PayloadEvent};

use crate::OpenActionResult as Result;

use serde::Serialize;

pub const DEVICE_LAYOUT_VERSION: u8 = 1;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceLayout {
	pub canvas: DeviceLayoutCanvas,
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub surfaces: Vec<DeviceLayoutSurface>,
	pub controls: Vec<DeviceLayoutControl>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceLayoutCanvas {
	pub width: u16,
	pub height: u16,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub unit: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceLayoutSurface {
	pub id: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub kind: Option<DeviceLayoutSurfaceKind>,
	pub x: u16,
	pub y: u16,
	pub width: u16,
	pub height: u16,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub pixel_width: Option<u16>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub pixel_height: Option<u16>,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum DeviceLayoutSurfaceKind {
	#[serde(rename = "display")]
	Display,
	#[serde(rename = "touchstrip")]
	TouchStrip,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "shape", rename_all = "camelCase")]
pub enum DeviceLayoutControl {
	#[serde(rename_all = "camelCase")]
	Rect {
		controller: String,
		position: u8,
		x: u16,
		y: u16,
		width: u16,
		height: u16,
		#[serde(skip_serializing_if = "Option::is_none")]
		pixel_width: Option<u16>,
		#[serde(skip_serializing_if = "Option::is_none")]
		pixel_height: Option<u16>,
		#[serde(skip_serializing_if = "Option::is_none")]
		surface: Option<String>,
	},
	#[serde(rename_all = "camelCase")]
	Circle {
		controller: String,
		position: u8,
		cx: u16,
		cy: u16,
		r: u16,
		#[serde(skip_serializing_if = "Option::is_none")]
		pixel_width: Option<u16>,
		#[serde(skip_serializing_if = "Option::is_none")]
		pixel_height: Option<u16>,
		#[serde(skip_serializing_if = "Option::is_none")]
		surface: Option<String>,
	},
}

fn is_false(value: &bool) -> bool {
	!*value
}

#[derive(Clone, Default, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCapabilities {
	pub batch_images: bool,
	#[serde(skip_serializing_if = "is_false")]
	pub binary_batch: bool,
	#[serde(skip_serializing_if = "is_false")]
	pub hardware_background_layer: bool,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub key_rotation: Option<u16>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub has_display: Option<bool>,
}

#[derive(Clone, Default, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRegistrationOptions {
	#[serde(skip_serializing_if = "Option::is_none")]
	pub layout_version: Option<u8>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub layout: Option<DeviceLayout>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub capabilities: Option<DeviceCapabilities>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
	pub id: String,
	pub name: String,
	pub rows: u8,
	pub columns: u8,
	pub encoders: u8,
	pub r#type: u8,
	#[serde(flatten)]
	pub options: DeviceRegistrationOptions,
}

#[derive(Serialize)]
pub struct PressPayload {
	pub device: String,
	pub position: u8,
}

#[derive(Serialize)]
pub struct TicksPayload {
	pub device: String,
	pub position: u8,
	pub ticks: i16,
}

#[derive(Serialize)]
pub struct TouchscreenPressPayload {
	pub device: String,
	pub position: u8,
	pub x: u16,
	pub y: u16,
	pub hold: bool,
}

impl OutboundEventManager {
	pub async fn register_device(
		&mut self,
		id: String,
		name: String,
		rows: u8,
		columns: u8,
		encoders: u8,
		r#type: u8,
	) -> Result<()> {
		self.register_device_with_options(
			id,
			name,
			rows,
			columns,
			encoders,
			r#type,
			DeviceRegistrationOptions::default(),
		)
		.await
	}

	#[allow(clippy::too_many_arguments)]
	pub async fn register_device_with_options(
		&mut self,
		id: String,
		name: String,
		rows: u8,
		columns: u8,
		encoders: u8,
		r#type: u8,
		options: DeviceRegistrationOptions,
	) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "registerDevice",
			payload: DeviceInfo {
				id,
				name,
				rows,
				columns,
				encoders,
				r#type,
				options,
			},
		})
		.await
	}

	pub async fn deregister_device(&mut self, id: String) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "deregisterDevice",
			payload: id,
		})
		.await
	}

	pub async fn rerender_images(&mut self, id: String) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "rerenderImages",
			payload: id,
		})
		.await
	}

	pub async fn key_down(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "keyDown",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn key_up(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "keyUp",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn encoder_change(&mut self, device: String, position: u8, ticks: i16) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "encoderChange",
			payload: TicksPayload {
				device,
				position,
				ticks,
			},
		})
		.await
	}

	pub async fn encoder_down(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "encoderDown",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn encoder_up(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "encoderUp",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn touchscreen_press(&mut self, device: String, position: u8, x: u16, y: u16, hold: bool) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "touchscreenPress",
			payload: TouchscreenPressPayload {
				device,
				position,
				x,
				y,
				hold,
			},
		})
		.await
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn serialises_device_registration_with_and_without_layout() {
		let plain = serde_json::to_value(DeviceInfo {
			id: "dev-1".into(),
			name: "Test Deck".into(),
			rows: 2,
			columns: 5,
			encoders: 4,
			r#type: 7,
			options: DeviceRegistrationOptions::default(),
		})
		.unwrap();
		assert!(plain.get("layout").is_none());
		assert!(plain.get("layoutVersion").is_none());

		let with_layout = serde_json::to_value(DeviceInfo {
			id: "dev-1".into(),
			name: "Test Deck".into(),
			rows: 2,
			columns: 5,
			encoders: 4,
			r#type: 7,
			options: DeviceRegistrationOptions {
				layout_version: Some(DEVICE_LAYOUT_VERSION),
				layout: Some(DeviceLayout {
					canvas: DeviceLayoutCanvas {
						width: 800,
						height: 480,
						unit: Some("px".into()),
					},
					surfaces: vec![DeviceLayoutSurface {
						id: "touchstrip".into(),
						kind: Some(DeviceLayoutSurfaceKind::TouchStrip),
						x: 0,
						y: 344,
						width: 800,
						height: 130,
						pixel_width: Some(800),
						pixel_height: Some(130),
					}],
					controls: vec![DeviceLayoutControl::Rect {
						controller: "Keypad".into(),
						position: 0,
						x: 32,
						y: 24,
						width: 112,
						height: 112,
						pixel_width: Some(112),
						pixel_height: Some(112),
						surface: None,
					}],
				}),
				capabilities: Some(DeviceCapabilities {
					batch_images: true,
					binary_batch: true,
					hardware_background_layer: true,
					key_rotation: Some(180),
					has_display: Some(true),
				}),
			},
		})
		.unwrap();
		assert_eq!(with_layout["layoutVersion"], 1);
		assert_eq!(with_layout["layout"]["canvas"]["width"], 800);
		assert_eq!(with_layout["layout"]["surfaces"][0]["kind"], "touchstrip");
		assert_eq!(with_layout["capabilities"]["batchImages"], true);
		assert_eq!(with_layout["capabilities"]["binaryBatch"], true);
		assert_eq!(with_layout["capabilities"]["hardwareBackgroundLayer"], true);
		assert_eq!(with_layout["capabilities"]["keyRotation"], 180);
		assert_eq!(with_layout["capabilities"]["hasDisplay"], true);
	}
}
