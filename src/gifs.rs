//! The composer GIF picker. Only the search box goes to KLIPY. The demo
//! uses generated landscapes and makes no network requests.
use crate::app::AppEvent;
use crate::images::{self, ImageState, Loaded};
use futures_util::{StreamExt, stream};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui_image::picker::Picker;
use reqwest::{Client, Url};
use serde_json::Value;
use std::{io::Write, sync::Arc, time::Duration};
use tempfile::TempPath;
use tokio::sync::mpsc::UnboundedSender;
use unicode_segmentation::UnicodeSegmentation;

const COUNT: usize = 6;
type Result<T> = std::result::Result<T, &'static str>;

pub struct Item {
    pub title: String,
    preview: String,
    full: String,
}

pub enum Update {
    Results(Result<(Vec<Item>, bool)>),
    Preview(usize, Result<Loaded>),
    File(Result<TempPath>),
}

pub struct Search {
    pub query: String,
    pub items: Vec<Item>,
    pub previews: Vec<ImageState>,
    pub selected: usize,
    pub columns: usize,
    pub page: usize,
    pub more: bool,
    pub note: &'static str,
    pub demo: bool,
    key: Option<String>,
    attaching: Option<tokio::task::JoinHandle<()>>,
    pixels: (u32, u32),
    animate: bool,
    tx: UnboundedSender<AppEvent>,
    // Replaced on every request, including when reopening the same query.
    request: Arc<()>,
    work: Option<tokio::task::JoinHandle<()>>,
}

impl Drop for Search {
    fn drop(&mut self) {
        if let Some(work) = self.attaching.take() {
            work.abort();
        }
        if let Some(work) = self.work.take() {
            work.abort();
        }
    }
}

impl Search {
    pub fn new(demo: bool, picker: &Picker, animate: bool, tx: UnboundedSender<AppEvent>) -> Self {
        let font = picker.font_size();
        let mut search = Self {
            query: String::new(),
            items: vec![],
            previews: vec![],
            selected: 0,
            columns: 3,
            page: 1,
            more: false,
            note: "",
            demo,
            key: if demo {
                None
            } else {
                configured_key(&crate::config::settings().gifs.klipy_api_key)
            },
            attaching: None,
            pixels: (
                (18 * u32::from(font.width)).min(256),
                (6 * u32::from(font.height)).min(192),
            ),
            animate,
            tx,
            request: Arc::new(()),
            work: None,
        };
        search.load(picker);
        search
    }

    fn start(&mut self) -> impl Fn(Update) + Send + use<> {
        if let Some(work) = self.work.take() {
            work.abort();
        }
        self.request = Arc::new(());
        self.post()
    }

    fn post(&self) -> impl Fn(Update) + Send + use<> {
        let id = self.request.clone();
        let tx = self.tx.clone();
        move |update| {
            let _ = tx.send(AppEvent::Gif(id.clone(), update));
        }
    }

    fn load(&mut self, picker: &Picker) {
        self.selected = 0;
        self.items.clear();
        self.previews.clear();
        self.more = false;
        self.note = "Searching…";
        if self.demo {
            const TITLES: [&str; COUNT] = [
                "Sunrise",
                "Sunset",
                "Morning hike",
                "Mountain sky",
                "Sunny day",
                "Evening glow",
            ];
            let query = self.query.trim().to_lowercase();
            self.items = TITLES
                .into_iter()
                .filter(|s| s.to_lowercase().contains(&query))
                .map(|s| Item {
                    title: s.into(),
                    preview: String::new(),
                    full: String::new(),
                })
                .collect();
            self.demo_previews(picker);
            self.note = if self.items.is_empty() {
                "No matches"
            } else {
                ""
            };
            return;
        }
        let Some(key) = self.key.clone() else {
            self.note = "Get an app key at https://partner.klipy.com/
Enter it during fizz setup, or run fizz config
and set klipy_api_key under [gifs].
Restart Fizz to use it.";
            return;
        };
        let post = self.start();
        let (query, page, pixels, animate) =
            (self.query.clone(), self.page, self.pixels, self.animate);
        self.work = Some(tokio::spawn(async move {
            // Let a burst of keystrokes cost one request.
            tokio::time::sleep(Duration::from_millis(350)).await;
            let client = match client() {
                Ok(client) => client,
                Err(e) => return post(Update::Results(Err(e))),
            };
            let (items, more) = match fetch(&client, &key, query.trim(), page).await {
                Ok(results) => results,
                Err(e) => return post(Update::Results(Err(e))),
            };
            let urls: Vec<_> = items.iter().map(|i| i.preview.clone()).collect();
            post(Update::Results(Ok((items, more))));
            stream::iter(urls.into_iter().enumerate())
                .for_each_concurrent(3, |(i, url)| {
                    let (client, post) = (&client, &post);
                    async move {
                        let result = preview(client, &url, pixels, animate).await;
                        post(Update::Preview(i, result));
                    }
                })
                .await;
        }));
    }

    pub fn update(&mut self, id: Arc<()>, update: Update, picker: &Picker) -> Option<TempPath> {
        if !Arc::ptr_eq(&id, &self.request) {
            return None;
        }
        match update {
            Update::Results(Ok((items, more))) => {
                self.more = more;
                self.note = if items.is_empty() { "No matches" } else { "" };
                self.previews = items.iter().map(|_| ImageState::Loading).collect();
                self.items = items;
            }
            Update::Preview(i, result) => {
                self.previews[i] = ImageState::from_loaded(picker, result.ok());
            }
            Update::File(Ok(path)) => return Some(path),
            Update::File(Err(e)) => {
                self.attaching = None;
                self.note = e;
            }
            Update::Results(Err(e)) => self.note = e,
        }
        None
    }

    pub fn needs_setup(&self) -> bool {
        !self.demo && self.key.is_none()
    }

    pub fn key(&mut self, key: KeyEvent, picker: &Picker) -> Option<TempPath> {
        if self.attaching.is_some() || self.needs_setup() {
            return None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if !self.items.is_empty() {
            self.note = "";
        }
        let last = self.items.len().saturating_sub(1);
        match key.code {
            KeyCode::Left => self.selected = self.selected.saturating_sub(1),
            KeyCode::Right => self.selected = (self.selected + 1).min(last),
            KeyCode::Up => self.selected = self.selected.saturating_sub(self.columns),
            KeyCode::Down => self.selected = (self.selected + self.columns).min(last),
            KeyCode::PageDown if self.more => {
                self.page += 1;
                self.load(picker);
            }
            KeyCode::PageUp if self.page > 1 => {
                self.page -= 1;
                self.load(picker);
            }
            KeyCode::Enter if !self.items.is_empty() => {
                let item = &self.items[self.selected];
                if self.demo {
                    return match demo_file(&item.title) {
                        Ok(path) => Some(path),
                        Err(e) => {
                            self.note = e;
                            None
                        }
                    };
                }
                let url = item.full.clone();
                self.note = "Getting GIF…";
                let post = self.post();
                self.attaching = Some(tokio::spawn(async move {
                    post(Update::File(download(&url).await));
                }));
            }
            KeyCode::Backspace if !self.query.is_empty() => {
                self.query
                    .truncate(self.query.grapheme_indices(true).next_back().unwrap().0);
                self.page = 1;
                self.load(picker);
            }
            KeyCode::Char('u') if ctrl => {
                self.query.clear();
                self.page = 1;
                self.load(picker);
            }
            KeyCode::Char(c) if !ctrl && !c.is_control() && self.query.len() < 128 => {
                self.query.push(c);
                self.page = 1;
                self.load(picker);
            }
            _ => {}
        }
        None
    }

    fn demo_previews(&mut self, picker: &Picker) {
        for item in &self.items {
            let loaded = if self.animate {
                Loaded::Frames(crate::demo::animation(&item.title, self.pixels))
            } else {
                Loaded::Still(crate::demo::picture(&item.title, self.pixels))
            };
            self.previews
                .push(ImageState::from_loaded(picker, Some(loaded)));
        }
    }
}

fn client() -> Result<Client> {
    Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Couldn't start GIF search")
}

// The API key is part of the URL. Never display or log reqwest errors.
async fn bytes(request: reqwest::RequestBuilder, limit: usize) -> Result<Vec<u8>> {
    let mut response = request.send().await.map_err(|_| "Can't reach KLIPY")?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => return Err("KLIPY refused access. Check your key."),
        429 => return Err("KLIPY request limit reached. Try later."),
        _ => return Err("KLIPY request failed"),
    }
    let mut body = vec![];
    while let Some(chunk) = response.chunk().await.map_err(|_| "Download interrupted")? {
        if body.len() + chunk.len() > limit {
            return Err("GIF too large");
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

pub fn configured_key(setting: &str) -> Option<String> {
    choose_key(std::env::var("KLIPY_API_KEY").ok(), setting, || {
        std::fs::read_to_string(crate::config::config_path().with_file_name("klipy-key")).ok()
    })
}

fn choose_key(
    env: Option<String>,
    setting: &str,
    fallback: impl FnOnce() -> Option<String>,
) -> Option<String> {
    env.filter(|key| !key.trim().is_empty())
        .or_else(|| (!setting.trim().is_empty()).then(|| setting.to_owned()))
        .or_else(fallback)
        .map(|key| key.trim().to_owned())
        .filter(|key| !key.is_empty())
}

pub fn valid_key_format(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

async fn fetch(client: &Client, key: &str, query: &str, page: usize) -> Result<(Vec<Item>, bool)> {
    if !valid_key_format(key) {
        return Err("Invalid KLIPY key. Check klipy_api_key in [gifs] or KLIPY_API_KEY.");
    }
    let endpoint = if query.is_empty() {
        "trending"
    } else {
        "search"
    };
    let mut request = client
        .get(format!(
            "https://api.klipy.com/api/v1/{key}/gifs/{endpoint}"
        ))
        .query(&[("page", page), ("per_page", COUNT)]);
    if !query.is_empty() {
        request = request.query(&[("q", query)]);
    }
    let data = bytes(request, 1024 * 1024).await?;
    parse(&data)
}

fn parse(data: &[u8]) -> Result<(Vec<Item>, bool)> {
    let json: Value = serde_json::from_slice(data).map_err(|_| "Invalid KLIPY response")?;
    let rows = json["data"]["data"]
        .as_array()
        .ok_or("KLIPY search failed. Check your key.")?;
    let items = rows
        .iter()
        .filter_map(|row| {
            let gif = |size: &str| {
                let link = row["file"][size]["gif"]["url"].as_str()?;
                let url = Url::parse(link).ok()?;
                (url.scheme() == "https"
                    && url.host_str().is_some_and(|h| h.ends_with(".klipy.com")))
                .then(|| link.to_owned())
            };
            let full = gif("md").or_else(|| gif("hd")).or_else(|| gif("sm"))?;
            let preview = gif("xs")
                .or_else(|| gif("sm"))
                .unwrap_or_else(|| full.clone());
            let title = row["title"]
                .as_str()
                .unwrap_or("GIF")
                .chars()
                .filter(|c| !c.is_control())
                .take(120)
                .collect();
            Some(Item {
                title,
                preview,
                full,
            })
        })
        .take(COUNT)
        .collect();
    Ok((items, json["data"]["has_next"].as_bool().unwrap_or(false)))
}

async fn preview(client: &Client, url: &str, pixels: (u32, u32), animate: bool) -> Result<Loaded> {
    let data = bytes(client.get(url), 2 * 1024 * 1024).await?;
    tokio::task::spawn_blocking(move || {
        if animate && let Ok(Some(frames)) = images::decode_gif(&data, pixels) {
            return Ok(Loaded::Frames(frames));
        }
        let image = images::decode(&data).map_err(|_| "Invalid preview")?;
        Ok(Loaded::Still(images::shrink(image, pixels.0, pixels.1)))
    })
    .await
    .map_err(|_| "Preview failed")?
}

async fn download(url: &str) -> Result<TempPath> {
    let data = bytes(client()?.get(url), 12 * 1024 * 1024).await?;
    tokio::task::spawn_blocking(move || {
        if !matches!(image::guess_format(&data), Ok(image::ImageFormat::Gif))
            || images::decode(&data).is_err()
        {
            return Err("Invalid GIF");
        }
        let mut file = temporary()?;
        file.write_all(&data).map_err(|_| "Couldn't save GIF")?;
        Ok(file.into_temp_path())
    })
    .await
    .map_err(|_| "GIF download failed")?
}

fn temporary() -> Result<tempfile::NamedTempFile> {
    tempfile::Builder::new()
        .prefix("fizz-")
        .suffix(".gif")
        .tempfile()
        .map_err(|_| "Couldn't create GIF")
}

fn demo_file(title: &str) -> Result<TempPath> {
    let mut file = temporary()?;
    {
        let mut encoder = image::codecs::gif::GifEncoder::new_with_speed(&mut file, 20);
        for (frame, delay) in crate::demo::animation(title, (120, 80)) {
            let delay = image::Delay::from_saturating_duration(delay);
            encoder
                .encode_frame(image::Frame::from_parts(frame.into_rgba8(), 0, 0, delay))
                .map_err(|_| "Couldn't create GIF")?;
        }
    }
    Ok(file.into_temp_path())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_key_the_picker_explains_setup_and_stays_offline() {
        let (tx, _) = tokio::sync::mpsc::unbounded_channel();
        let picker = Picker::halfblocks();
        let mut search = Search::new(true, &picker, false, tx);
        search.demo = false;
        search.load(&picker);
        assert!(search.needs_setup());
        assert!(search.note.contains("fizz config"));
        assert!(search.note.contains("klipy_api_key"));
        search.key(
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
            &picker,
        );
        assert!(search.query.is_empty() && search.work.is_none());
    }

    #[test]
    fn key_precedence_and_empty_settings() {
        let legacy = || Some("file-key\n".to_string());
        assert_eq!(
            choose_key(Some("env".into()), "configured", legacy).as_deref(),
            Some("env")
        );
        assert_eq!(
            choose_key(None, "  configured ", || panic!("unnecessary file read")).as_deref(),
            Some("configured")
        );
        assert_eq!(
            choose_key(Some(" ".into()), "", legacy).as_deref(),
            Some("file-key")
        );
        assert_eq!(choose_key(None, "", || None), None);
    }

    #[test]
    fn results_use_small_previews_and_skip_unusable_items() {
        let response = serde_json::json!({"data": {"has_next": true, "data": [
            {"title":"A\nGIF", "file":{
                "md":{"gif":{"url":"https://static.klipy.com/send.gif"}},
                "xs":{"gif":{"url":"https://static.klipy.com/preview.gif"}}
            }},
            {"type":"ad"},
            {"file":{"hd":{"gif":{"url":"https://fakeklipy.com/full.gif"}}}},
            {"file":{"md":{"gif":{"url":"http://static.klipy.com/full.gif"}}}}
        ]}});
        let (items, more) = parse(&serde_json::to_vec(&response).unwrap()).unwrap();
        assert!(more);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "AGIF");
        assert!(items[0].preview.ends_with("/preview.gif"));
        assert!(items[0].full.ends_with("/send.gif"));
        assert!(parse(b"{}").is_err());
    }

    #[test]
    fn a_late_download_cannot_attach_to_a_new_search() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let picker = Picker::halfblocks();
        let mut search = Search::new(true, &picker, false, tx);
        let old = search.request.clone();
        let _post = search.start();
        let file = temporary().unwrap().into_temp_path();
        let path = file.to_path_buf();
        assert!(
            search
                .update(old, Update::File(Ok(file)), &picker)
                .is_none()
        );
        assert!(!path.exists());
    }
}
