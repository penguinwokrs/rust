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

pub const BINARY_BATCH_MAGIC: &[u8; 4] = b"ODBF";
pub const BINARY_BATCH_VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BinaryImageFormat {
	None = 0,
	Jpeg = 1,
	Png = 2,
	PreEncodedJpeg = 3,
}

impl BinaryImageFormat {
	fn from_u8(value: u8) -> Option<Self> {
		match value {
			0 => Some(Self::None),
			1 => Some(Self::Jpeg),
			2 => Some(Self::Png),
			3 => Some(Self::PreEncodedJpeg),
			_ => None,
		}
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BinaryBatchImageItem {
	pub controller: Option<String>,
	pub position: Option<u8>,
	pub format: BinaryImageFormat,
	pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetImagesBinaryEvent {
	pub device: String,
	pub frame_id: u32,
	pub images: Vec<BinaryBatchImageItem>,
}

pub fn encode_binary_batch(event: &SetImagesBinaryEvent) -> Vec<u8> {
	let device_bytes = event.device.as_bytes();
	let device_len = u16::try_from(device_bytes.len()).unwrap_or(u16::MAX) as usize;
	let slot_count = u16::try_from(event.images.len()).unwrap_or(u16::MAX) as usize;
	let payload_total: usize = event
		.images
		.iter()
		.take(slot_count)
		.map(|item| 7 + item.data.len())
		.sum();

	let mut buf = Vec::with_capacity(14 + device_len + payload_total);
	buf.extend_from_slice(BINARY_BATCH_MAGIC);
	buf.push(BINARY_BATCH_VERSION);
	buf.push(0); // flags
	buf.extend_from_slice(&(device_len as u16).to_be_bytes());
	buf.extend_from_slice(&device_bytes[..device_len]);
	buf.extend_from_slice(&event.frame_id.to_be_bytes());
	buf.extend_from_slice(&(slot_count as u16).to_be_bytes());

	for item in event.images.iter().take(slot_count) {
		let controller_tag = match item.controller.as_deref() {
			Some("Keypad") => 1u8,
			Some("Encoder") => 2u8,
			Some("Infobar") => 3u8,
			_ => 0u8,
		};
		buf.push(controller_tag);
		buf.push(item.position.unwrap_or(u8::MAX));
		buf.push(item.format as u8);
		buf.extend_from_slice(&(item.data.len() as u32).to_be_bytes());
		buf.extend_from_slice(&item.data);
	}

	buf
}

pub fn decode_binary_batch(bytes: &[u8]) -> Option<SetImagesBinaryEvent> {
	if bytes.len() < 14 || &bytes[0..4] != BINARY_BATCH_MAGIC || bytes[4] != BINARY_BATCH_VERSION {
		return None;
	}
	let device_len = u16::from_be_bytes([bytes[6], bytes[7]]) as usize;
	let header_end = 8usize.checked_add(device_len)?.checked_add(6)?;
	if bytes.len() < header_end {
		return None;
	}
	let device = std::str::from_utf8(&bytes[8..8 + device_len]).ok()?.to_owned();
	let frame_offset = 8 + device_len;
	let frame_id = u32::from_be_bytes([
		bytes[frame_offset],
		bytes[frame_offset + 1],
		bytes[frame_offset + 2],
		bytes[frame_offset + 3],
	]);
	let slot_count = u16::from_be_bytes([bytes[frame_offset + 4], bytes[frame_offset + 5]]) as usize;

	let mut cursor = header_end;
	let mut images = Vec::with_capacity(slot_count);
	for _ in 0..slot_count {
		if cursor.checked_add(7)? > bytes.len() {
			return None;
		}
		let controller = match bytes[cursor] {
			0 => None,
			1 => Some("Keypad".to_owned()),
			2 => Some("Encoder".to_owned()),
			3 => Some("Infobar".to_owned()),
			_ => return None,
		};
		let raw_pos = bytes[cursor + 1];
		let position = if controller.is_none() && raw_pos == u8::MAX {
			None
		} else {
			Some(raw_pos)
		};
		let format = BinaryImageFormat::from_u8(bytes[cursor + 2])?;
		let data_len = u32::from_be_bytes([
			bytes[cursor + 3],
			bytes[cursor + 4],
			bytes[cursor + 5],
			bytes[cursor + 6],
		]) as usize;
		cursor += 7;
		let end = cursor.checked_add(data_len)?;
		if end > bytes.len() {
			return None;
		}
		images.push(BinaryBatchImageItem {
			controller,
			position,
			format,
			data: bytes[cursor..end].to_vec(),
		});
		cursor = end;
	}

	Some(SetImagesBinaryEvent {
		device,
		frame_id,
		images,
	})
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceBackgroundDidChangeEvent {
	pub device: String,
	#[serde(default)]
	pub background_transparent: bool,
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

	#[test]
	fn roundtrips_binary_batch_frame() {
		let original = SetImagesBinaryEvent {
			device: "dev-1".into(),
			frame_id: 42,
			images: vec![
				BinaryBatchImageItem {
					controller: Some("Keypad".into()),
					position: Some(3),
					format: BinaryImageFormat::PreEncodedJpeg,
					data: vec![0xFF, 0xD8, 0xFF, 0xD9],
				},
				BinaryBatchImageItem {
					controller: Some("Encoder".into()),
					position: Some(1),
					format: BinaryImageFormat::Jpeg,
					data: vec![1, 2, 3],
				},
				BinaryBatchImageItem {
					controller: Some("Keypad".into()),
					position: Some(0),
					format: BinaryImageFormat::None,
					data: vec![],
				},
			],
		};
		let encoded = encode_binary_batch(&original);
		let decoded = decode_binary_batch(&encoded).expect("valid ODBF frame should decode");
		assert_eq!(decoded, original);
		assert!(decode_binary_batch(&encoded[..encoded.len() - 1]).is_none());
		assert!(decode_binary_batch(b"NOPE1234567890").is_none());
	}
}
