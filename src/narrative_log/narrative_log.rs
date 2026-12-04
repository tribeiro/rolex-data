use askama::Template;
use serde_json::Value;
use std::{collections::HashMap, error::Error};
use thiserror::Error as ThisError;
use url::Url;

#[derive(Clone, Debug, Eq, ThisError, PartialEq)]
#[error("{0}")]
pub struct ErrorRetrievingNarrativeLog(String);

#[derive(Debug, Deserialize, Serialize, Default, Template)]
#[template(path = "log_entry.html", ext = "html")]
pub struct NarrativeLog {
    id: String,
    site_id: String,
    message_text: String,
    level: usize,
    tags: Vec<String>,
    urls: Vec<String>,
    time_lost: f32,
    date_begin: String,
    user_id: String,
    user_agent: String,
    is_human: bool,
    is_valid: bool,
    date_added: String,
    date_invalidated: Option<String>,
    parent_id: Option<String>,
    systems: Option<Vec<String>>,
    subsystems: Option<Vec<String>>,
    cscs: Option<Vec<String>>,
    date_end: String,
    components: Option<Vec<String>>,
    primary_software_components: Option<Vec<String>>,
    primary_hardware_components: Option<Vec<String>>,
    category: Option<String>,
    time_lost_type: Option<String>,
    components_json: Option<HashMap<String, Value>>,
}

impl NarrativeLog {
    pub fn get_date_added(&self) -> &str {
        &self.date_added
    }

    pub fn get_formatted_message_text(&self) -> String {
        self.message_text
            .replace("\r\n", "<br>")
            .replace('\n', "<br>")
            .to_owned()
    }

    pub fn get_labels(&self) -> Vec<String> {
        self.components_json
            .clone()
            .unwrap_or(HashMap::from([(
                "None".to_string(),
                Value::String("".to_string()),
            )]))
            .iter()
            .map(|(_, value)| value.to_string().replace("\"", ""))
            .collect::<Vec<String>>()
    }

    pub fn get_labels_as_str(&self) -> String {
        self.get_labels()
            .into_iter()
            .map(|label| label + " ")
            .collect()
    }

    pub fn get_attached_images(&self) -> Vec<String> {
        self.urls
            .iter()
            .filter_map(|url| {
                if url.ends_with(".jpeg") || url.ends_with(".jpg") || url.ends_with(".png") {
                    Some(url.to_owned())
                } else {
                    None
                }
            })
            .collect()
    }
    pub async fn retrieve(
        url: &str,
        params: &Option<HashMap<String, String>>,
    ) -> Result<Vec<NarrativeLog>, Box<dyn Error>> {
        let url = {
            let mut url = Url::parse(url)?;

            if let Some(params) = params {
                for (key, value) in params {
                    url.query_pairs_mut().append_pair(key, value);
                }
            }
            url
        };

        let response = reqwest::get(&url.to_string()).await?;

        let response_text = response.text().await?;

        match serde_json::from_str(&response_text) {
            Ok(narrative_logs) => Ok(narrative_logs),
            Err(err) => Err(Box::new(ErrorRetrievingNarrativeLog(format!(
                "{err}: {response_text}"
            )))),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_deserialize() {
        let narrative_log_json = r#"{"id":"04be0aef-e22a-4742-a5c0-0dab847ec237","site_id":"summit","message_text":"LOVE OLE test from upper panel","level":0,"tags":["observatorysoftwaretools","love"],"urls":[],"time_lost":24.01,"date_begin":"2023-02-19T17:17:09.794000","user_id":"admin@love02.cp.lsst.org","user_agent":"LOVE","is_human":true,"is_valid":true,"date_added":"2023-02-20T17:20:19.169017","date_invalidated":null,"parent_id":null,"systems":["ObservatorySoftwareTools"],"subsystems":["LOVE"],"cscs":[],"date_end":"2023-02-20T17:17:46.794000","components":null,"primary_software_components":null,"primary_hardware_components":null,"category":"None"}"#;

        let narrative_log: NarrativeLog = serde_json::from_str(narrative_log_json).unwrap();

        assert_eq!(narrative_log.id, "04be0aef-e22a-4742-a5c0-0dab847ec237");
        assert_eq!(narrative_log.site_id, "summit");
        assert_eq!(narrative_log.message_text, "LOVE OLE test from upper panel");
        assert_eq!(narrative_log.level, 0);

        assert_eq!(narrative_log.tags.len(), 2);
        let val1 = "observatorysoftwaretools".to_owned();
        let val2 = "love".to_owned();
        assert!(narrative_log.tags.contains(&val1));
        assert!(narrative_log.tags.contains(&val2));
        assert!(narrative_log.urls.is_empty());

        assert_eq!(narrative_log.time_lost, 24.01);
        assert_eq!(narrative_log.date_begin, "2023-02-19T17:17:09.794000");
        assert_eq!(narrative_log.user_id, "admin@love02.cp.lsst.org");
        assert_eq!(narrative_log.user_agent, "LOVE");
        assert_eq!(narrative_log.is_human, true);
        assert_eq!(narrative_log.is_valid, true);
        assert_eq!(narrative_log.date_added, "2023-02-20T17:20:19.169017");
        assert_eq!(narrative_log.date_invalidated, None);
        assert_eq!(narrative_log.parent_id, None);
        assert_eq!(narrative_log.date_end, "2023-02-20T17:17:46.794000");
        assert_eq!(narrative_log.components, None);
        assert_eq!(narrative_log.primary_software_components, None);
        assert_eq!(narrative_log.primary_hardware_components, None);
        assert_eq!(narrative_log.category.as_deref(), Some("None"));
    }

    #[test]
    fn test_deserialize_null_category() {
        // Entries created by the Watcher send a JSON null category,
        // instead of the "None" string sent by LOVE.
        let narrative_log_json = r#"{"id":"07d413e2-809d-452a-9e18-abf1e24af7b3","site_id":"summit","message_text":"alarm:eStop.ATPneumatics severity=4 ATPneumatics ENABLED and eStop triggered.","level":50,"tags":["watcher","alarm","make_log_entry"],"urls":[],"time_lost":0.0,"date_begin":"2026-12-02T18:27:13.753992","user_id":"saluser@watcher-94mnt","user_agent":"Watcher","is_human":false,"is_valid":true,"date_added":"2026-12-02T18:27:13.771318","date_invalidated":null,"parent_id":null,"systems":null,"subsystems":null,"cscs":null,"date_end":"2026-12-02T18:27:13.753992","components":null,"primary_software_components":null,"primary_hardware_components":null,"category":null,"time_lost_type":null,"components_json":null}"#;

        let narrative_log: NarrativeLog = serde_json::from_str(narrative_log_json).unwrap();

        assert_eq!(narrative_log.user_agent, "Watcher");
        assert_eq!(narrative_log.is_human, false);
        assert_eq!(narrative_log.category, None);
        assert_eq!(narrative_log.time_lost_type, None);
        assert!(narrative_log.components_json.is_none());
    }

    #[test]
    fn test_template() {
        let narrative_log_json = r#"{"id":"04be0aef-e22a-4742-a5c0-0dab847ec237","site_id":"summit","message_text":"LOVE OLE test from upper panel","level":0,"tags":["observatorysoftwaretools","love"],"urls":[],"time_lost":24.01,"date_begin":"2023-02-19T17:17:09.794000","user_id":"admin@love02.cp.lsst.org","user_agent":"LOVE","is_human":true,"is_valid":true,"date_added":"2023-02-20T17:20:19.169017","date_invalidated":null,"parent_id":null,"systems":["ObservatorySoftwareTools"],"subsystems":["LOVE"],"cscs":[],"date_end":"2023-02-20T17:17:46.794000","components":null,"primary_software_components":null,"primary_hardware_components":null,"category":"None"}"#;

        let narrative_log: NarrativeLog = serde_json::from_str(narrative_log_json).unwrap();

        let template = narrative_log.render().unwrap();

        assert!(template.contains("admin@love02.cp.lsst.org"))
    }
}
