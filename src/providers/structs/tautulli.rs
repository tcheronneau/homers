use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct TautulliResponse {
    pub response: ActivityResponse,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ActivityResponse {
    pub result: String,
    pub message: Option<String>,
    pub data: TautulliData,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TautulliData {
    Activity(Activity),
    Libraries(Vec<Library>),
}
impl From<TautulliData> for Activity {
    fn from(val: TautulliData) -> Self {
        match val {
            TautulliData::Activity(activity) => activity,
            _ => panic!("TautulliData is not Activity"),
        }
    }
}
impl From<TautulliData> for Vec<Library> {
    fn from(val: TautulliData) -> Self {
        match val {
            TautulliData::Libraries(libraries) => libraries,
            _ => panic!("TautulliData is not Libraries"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Activity {
    pub sessions: Vec<Session>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Session {
    #[serde(deserialize_with = "text_value")]
    pub media_type: String,
    #[serde(deserialize_with = "text_value")]
    pub progress_percent: String,
    #[serde(default, deserialize_with = "text_value")]
    pub quality_profile: String,
    #[serde(deserialize_with = "text_value")]
    pub user: String,
    #[serde(deserialize_with = "text_value")]
    pub title: String,
    #[serde(default, deserialize_with = "text_value")]
    pub grandparent_title: String,
    #[serde(default, deserialize_with = "text_value")]
    pub media_index: String,
    #[serde(default, deserialize_with = "text_value")]
    pub parent_media_index: String,
    #[serde(deserialize_with = "text_value")]
    pub state: String,
    #[serde(default, deserialize_with = "text_value")]
    pub video_full_resolution: String,
    #[serde(default, deserialize_with = "text_value")]
    pub video_decision: String,
    #[serde(default, deserialize_with = "text_value")]
    pub ip_address: String,
}

fn text_value<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Value::deserialize(deserializer)? {
        Value::String(value) => Ok(value),
        Value::Number(value) => Ok(value.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("expected text or number")),
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryResponse {
    #[serde(default)]
    #[serde(rename = "recordsFiltered")]
    pub records_filtered: Option<i64>,
    #[serde(default)]
    #[serde(rename = "recordsTotal")]
    pub records_total: Option<i64>,
    pub data: Vec<Library>,
    pub draw: i64,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    #[serde(rename = "section_id")]
    pub section_id: String,
    #[serde(rename = "section_name")]
    pub section_name: String,
    #[serde(rename = "section_type")]
    pub section_type: String,
    pub agent: String,
    pub thumb: String,
    pub art: String,
    pub count: String,
    #[serde(rename = "is_active")]
    pub is_active: i64,
    #[serde(rename = "parent_count")]
    pub parent_count: Option<String>,
    #[serde(rename = "child_count")]
    pub child_count: Option<String>,
}
impl std::fmt::Display for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.section_type == "show" {
            write!(
                f,
                "Library {} has {} shows {} seasons and {} episodes",
                self.section_name,
                self.count,
                self.parent_count.as_ref().unwrap(),
                self.child_count.as_ref().unwrap()
            )
        } else if self.section_type == "movie" {
            write!(f, "Library {} has {} movies", self.section_name, self.count)
        } else if self.section_type == "artist" {
            write!(
                f,
                "Library {} has {} artists {} albums {} tracks",
                self.section_name,
                self.count,
                self.parent_count.as_ref().unwrap(),
                self.child_count.as_ref().unwrap()
            )
        } else {
            write!(f, "Library {} has {} items", self.section_name, self.count)
        }
    }
}

// History response (separate from TautulliData since the structure differs)
#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryResponse {
    pub response: HistoryResponseInner,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryResponseInner {
    pub result: String,
    pub data: HistoryData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryData {
    #[serde(default)]
    #[serde(rename = "recordsTotal")]
    pub records_total: i64,
    #[serde(default)]
    pub data: Vec<HistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    #[serde(default)]
    pub date: i64,
    #[serde(default)]
    pub started: i64,
    #[serde(default)]
    pub stopped: i64,
    #[serde(default)]
    pub duration: i64,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub friendly_name: String,
    #[serde(default)]
    pub full_title: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub parent_title: String,
    #[serde(default)]
    pub grandparent_title: String,
    #[serde(default)]
    pub media_type: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub player: String,
    #[serde(default)]
    pub year: Value,
    #[serde(default)]
    pub percent_complete: i64,
    #[serde(default)]
    pub watched_status: f64,
    #[serde(default)]
    pub transcode_decision: String,
}

#[cfg(test)]
mod session_tests {
    use super::*;

    #[test]
    fn accepts_captured_activity_without_do_notify() {
        // Redacted get_activity response. The server omitted the legacy do_notify field.
        let response: TautulliResponse =
            serde_json::from_str(include_str!("../../../tests/fixtures/tautulli-activity.json"))
                .unwrap();
        let activity: Activity = response.response.data.into();
        assert_eq!(activity.sessions.len(), 1);
        let session = &activity.sessions[0];
        assert_eq!(session.state, "playing");
        assert_eq!(session.progress_percent, "42");
        assert_eq!(session.video_decision, "direct play");
    }

    #[test]
    fn accepts_modern_session_payload() {
        let response: TautulliResponse = serde_json::from_value(serde_json::json!({
            "response": {
                "result": "success",
                "data": {
                    "stream_count": "1",
                    "sessions": [{
                        "media_type": "movie",
                        "progress_percent": 17,
                        "user": "viewer",
                        "title": "Example",
                        "state": "playing",
                        "quality_profile": null,
                        "new_field": true
                    }]
                }
            }
        }))
        .unwrap();
        let activity: Activity = response.response.data.into();
        assert_eq!(activity.sessions[0].progress_percent, "17");
        assert_eq!(activity.sessions[0].quality_profile, "");
    }
}
