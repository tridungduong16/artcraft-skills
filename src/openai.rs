use crate::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use clap::Args;
use reqwest::{
    blocking::{Client, RequestBuilder, multipart},
    redirect::Policy,
};
use serde_json::{Value, json};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::NamedTempFile;

const API: &str = "https://api.openai.com/v1";
const INSTRUCTIONS: &str = "Bạn là chuyên gia chỉnh ánh sáng và màu cho ảnh RAW bằng LightCraft.     Đề xuất ít thay đổi có hiệu quả rõ nhất. Giữ nhận diện, bố cục và chi tiết thật.     Chỉ đặt target tuyệt đối khi context xác nhận ID, thang đo và giá trị hiện tại của control.     Với mask, mô tả vị trí, hình và độ chuyển tiếp. Nếu ảnh đã đạt, có thể để danh sách chỉnh trống.     Nêu dấu hiệu kiểm tra sau khi render. Trả lời bằng tiếng Việt.";

#[derive(Args)]
pub struct Suggest {
    preview: PathBuf,
    #[arg(long)]
    baseline: Option<PathBuf>,
    #[arg(long)]
    brief: Option<String>,
    #[arg(long)]
    context: Option<PathBuf>,
    #[arg(long, default_value = ".env")]
    env_file: PathBuf,
    #[arg(long, default_value = "gpt-5.4-mini")]
    model: String,
}

#[derive(Args)]
pub struct Reference {
    preview: PathBuf,
    #[arg(long)]
    prompt_file: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value = "auto")]
    size: String,
    #[arg(long, default_value = "high")]
    quality: String,
    #[arg(long, default_value = ".env")]
    env_file: PathBuf,
    #[arg(long, default_value = "gpt-image-2")]
    model: String,
}

pub fn suggest(args: Suggest) -> Result<()> {
    let key = api_key(&args.env_file)?;
    let payload = suggestion_payload(&args)?;
    let response = send(
        client(Duration::from_secs(120))?
            .post(format!("{API}/responses"))
            .bearer_auth(key)
            .json(&payload),
    )?;
    let proposal = parse_proposal(&response)?;
    println!("{}", serde_json::to_string_pretty(&proposal)?);
    Ok(())
}

fn suggestion_payload(args: &Suggest) -> Result<Value> {
    let mut content = vec![
        json!({"type": "input_text", "text": "Đây là preview LightCraft hiện tại."}),
        Preview::read(&args.preview)?.input_image(),
    ];
    if let Some(baseline) = &args.baseline {
        content.push(json!({"type": "input_text", "text": "Đây là ảnh mốc trước khi chỉnh."}));
        content.push(Preview::read(baseline)?.input_image());
    }
    if let Some(brief) = &args.brief {
        content.push(json!({"type": "input_text", "text": format!("Yêu cầu chỉnh ảnh: {brief}")}));
    }
    if let Some(context) = &args.context {
        let text = fs::read_to_string(context)?;
        content
            .push(json!({"type": "input_text", "text": format!("Thông tin LightCraft: {text}")}));
    }

    Ok(json!({
        "model": args.model,
        "store": false,
        "instructions": INSTRUCTIONS,
        "input": [{"role": "user", "content": content}],
        "text": {"format": {
            "type": "json_schema",
            "name": "lightcraft_proposal",
            "strict": true,
            "schema": proposal_schema()
        }}
    }))
}

fn proposal_schema() -> Value {
    let string = || json!({"type": "string"});
    let global = object_schema(json!({
        "control": string(),
        "target": {"type": ["number", "null"]},
        "adjustment": string(),
        "reason": string()
    }));
    let mask = object_schema(json!({
        "region": string(),
        "placement": string(),
        "adjustment": string(),
        "reason": string()
    }));
    object_schema(json!({
        "creative_direction": string(),
        "global_adjustments": {"type": "array", "items": global},
        "masks": {"type": "array", "items": mask},
        "review_checks": {"type": "array", "items": string()}
    }))
}

fn object_schema(properties: Value) -> Value {
    let required: Vec<_> = properties.as_object().unwrap().keys().cloned().collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}

fn parse_proposal(response: &Value) -> Result<Value> {
    if response["status"] != "completed" {
        return Err("OpenAI chưa hoàn tất đề xuất chỉnh ảnh.".into());
    }
    let messages = response["output"].as_array().into_iter().flatten();
    let mut text = String::new();
    for message in messages.filter(|message| message["type"] == "message") {
        for part in message["content"].as_array().into_iter().flatten() {
            match part["type"].as_str() {
                Some("refusal") => return Err("OpenAI từ chối phân tích ảnh.".into()),
                Some("output_text") => {
                    if let Some(fragment) = part["text"].as_str() {
                        text.push_str(fragment);
                    }
                }
                _ => {}
            }
        }
    }
    if text.is_empty() {
        return Err("OpenAI không trả về đề xuất chỉnh ảnh.".into());
    }
    Ok(serde_json::from_str(&text)?)
}

pub fn reference(args: Reference) -> Result<()> {
    if args.out.try_exists()? {
        return Err(format!("Đầu ra đã tồn tại: {}", args.out.display()).into());
    }
    let parent = args
        .out
        .parent()
        .filter(|path| !path.as_os_str().is_empty());
    let mut temporary = NamedTempFile::new_in(parent.unwrap_or_else(|| Path::new(".")))?;
    let key = api_key(&args.env_file)?;
    let prompt = fs::read_to_string(&args.prompt_file)?;
    if prompt.trim().is_empty() {
        return Err("Tệp prompt trống.".into());
    }
    let preview = Preview::read(&args.preview)?;
    let part = multipart::Part::bytes(preview.bytes)
        .file_name(preview.name)
        .mime_str(preview.media_type)?;
    let form = multipart::Form::new()
        .text("model", args.model)
        .text("prompt", prompt)
        .text("size", args.size)
        .text("quality", args.quality)
        .text("output_format", "png")
        .part("image[]", part);

    let response = send(
        client(Duration::from_secs(300))?
            .post(format!("{API}/images/edits"))
            .bearer_auth(key)
            .multipart(form),
    )?;
    let encoded = response["data"][0]["b64_json"]
        .as_str()
        .ok_or("OpenAI không trả về dữ liệu ảnh.")?;
    let image = STANDARD.decode(encoded)?;
    if !image.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("OpenAI không trả về ảnh PNG hợp lệ.".into());
    }
    temporary.write_all(&image)?;
    temporary.persist_noclobber(&args.out)?;
    println!("{}", args.out.display());
    Ok(())
}

struct Preview {
    bytes: Vec<u8>,
    media_type: &'static str,
    name: &'static str,
}

impl Preview {
    fn read(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        let (media_type, name) = if bytes.starts_with(b"\xff\xd8\xff") {
            ("image/jpeg", "preview.jpg")
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            ("image/png", "preview.png")
        } else {
            return Err(format!("Preview cần là JPEG hoặc PNG: {}", path.display()).into());
        };
        Ok(Self {
            bytes,
            media_type,
            name,
        })
    }

    fn input_image(self) -> Value {
        let encoded = STANDARD.encode(self.bytes);
        json!({
            "type": "input_image",
            "image_url": format!("data:{};base64,{encoded}", self.media_type),
            "detail": "high"
        })
    }
}

fn api_key(path: &Path) -> Result<String> {
    let entries = dotenvy::from_path_iter(path)
        .map_err(|_| format!("Không đọc được cấu hình từ {}.", path.display()))?;
    let mut key = None;
    for entry in entries {
        let (name, value) = entry.map_err(|_| "Cú pháp tệp .env không hợp lệ.")?;
        if name == "OPENAI_API_KEY" {
            key = Some(value);
        }
    }
    key.filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("Thiếu OPENAI_API_KEY trong {}.", path.display()).into())
}

fn client(timeout: Duration) -> Result<Client> {
    Ok(Client::builder()
        .redirect(Policy::none())
        .timeout(timeout)
        .build()?)
}

fn send(builder: RequestBuilder) -> Result<Value> {
    let response = builder.send()?;
    let status = response.status();
    if !status.is_success() {
        return Err(io::Error::other(format!("OpenAI API trả HTTP {}.", status.as_u16())).into());
    }
    Ok(response.json()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_key_from_selected_env_file() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            "OTHER_URL=https://example.test/\nOPENAI_API_KEY='fixture-key'"
        )
        .unwrap();
        assert_eq!(api_key(file.path()).unwrap(), "fixture-key");
    }

    #[test]
    fn suggestion_sends_ordered_image_inputs_with_a_strict_schema() {
        let files = tempfile::tempdir().unwrap();
        let preview = files.path().join("current.png");
        let baseline = files.path().join("baseline.jpg");
        fs::write(&preview, b"\x89PNG\r\n\x1a\n").unwrap();
        fs::write(&baseline, b"\xff\xd8\xff").unwrap();

        let request = suggestion_payload(&Suggest {
            preview,
            baseline: Some(baseline),
            brief: Some("Da tự nhiên".into()),
            context: None,
            env_file: PathBuf::from(".env"),
            model: "fixture-model".into(),
        })
        .unwrap();

        assert_eq!(request["store"], false);
        assert_eq!(request["text"]["format"]["type"], "json_schema");
        assert_eq!(request["text"]["format"]["strict"], true);
        assert_eq!(
            request["input"][0]["content"][1]["image_url"],
            "data:image/png;base64,iVBORw0KGgo="
        );
        assert_eq!(
            request["input"][0]["content"][3]["image_url"],
            "data:image/jpeg;base64,/9j/"
        );
        assert_eq!(
            request["input"][0]["content"][4]["text"],
            "Yêu cầu chỉnh ảnh: Da tự nhiên"
        );
    }

    #[test]
    fn only_completed_message_text_becomes_a_proposal() {
        let mut result = json!({
            "status": "completed",
            "output": [
                {"type": "reasoning", "content": [{"type": "output_text", "text": "private"}]},
                {"type": "message", "content": [
                    {"type": "output_text", "text": "{\"creative_direction\":"},
                    {"type": "output_text", "text": "\"Giữ ánh chiều\"}"}
                ]}
            ]
        });

        assert_eq!(
            parse_proposal(&result).unwrap()["creative_direction"],
            "Giữ ánh chiều"
        );
        result["output"][1]["content"][0]["type"] = json!("refusal");
        assert!(
            parse_proposal(&result)
                .unwrap_err()
                .to_string()
                .contains("từ chối")
        );
        result["status"] = json!("incomplete");
        assert!(
            parse_proposal(&result)
                .unwrap_err()
                .to_string()
                .contains("chưa hoàn tất")
        );
    }
}
