use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct GraphQLResponse {
    pub data: PuzzlePageQueryData,
}

#[derive(Debug, Deserialize)]
pub struct PuzzlePageQueryData {
    pub puzzles: Vec<Puzzle>,
}

#[derive(Debug, Deserialize)]
pub struct Puzzle {
    pub id: i64,
    pub title: String,
    pub user: User,
    pub content: String,
    pub genre: String,
    pub yami: String,
    pub anonymous: bool,
    pub status: String,
    pub created: String,
    pub modified: String,
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: i64,
    pub nickname: String,
}

impl Puzzle {
    pub fn display_name(&self, anonymize_name: &str) -> String {
        if self.anonymous {
            anonymize_name.to_string()
        } else {
            self.user.nickname.clone()
        }
    }

    pub fn genre_label(&self) -> &str {
        match self.genre.as_str() {
            "CLASSIC" => "ウミガメのスープ",
            "LITTLE_ALBAT" => "亀夫君問題",
            "OTHERS" => "新＆形式",
            "TWENTY_QUESTIONS" => "２０の扉",
            other => other,
        }
    }

    pub fn yami_label(&self) -> Option<&str> {
        match self.yami.as_str() {
            "NORMAL" => Some("闇スープ"),
            "LONGTERM" => Some("闇＆常駐"),
            "NONE" => None,
            other => {
                eprintln!("Warning: unknown yami value: {}", other);
                None
            }
        }
    }

    pub fn display_title(&self) -> String {
        let mut parts = Vec::new();
        parts.push(self.genre_label().to_string());
        if let Some(yami) = self.yami_label() {
            parts.push(yami.to_string());
        }
        format!("[{}] {}", parts.join("+"), self.title)
    }

    pub fn url(&self) -> String {
        format!("https://www.cindythink.com/puzzle/{}", self.id)
    }

    pub fn parsed_created(&self) -> Option<chrono::DateTime<chrono::FixedOffset>> {
        chrono::DateTime::parse_from_rfc3339(&self.created).ok()
    }

    pub fn parsed_modified(&self) -> Option<chrono::DateTime<chrono::FixedOffset>> {
        chrono::DateTime::parse_from_rfc3339(&self.modified).ok()
    }
}
