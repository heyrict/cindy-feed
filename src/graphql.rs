use anyhow::Result;
use crate::models::GraphQLResponse;

pub async fn fetch_puzzles(limit: usize) -> Result<Vec<crate::models::Puzzle>> {
    let query = format!(
        r#"{{
  "query": "query PuzzlePageQuery {{ puzzles(limit: {limit}, filter: {{status: {{ neAll: [HIDDEN, FORCE_HIDDEN] }} }}, order: {{ id: DESC }}) {{ id title user {{ id nickname }} content genre yami anonymous status created modified }} }}",
  "variables": {{}}
}}"#,
        limit = limit,
    );

    let client = reqwest::Client::new();
    let resp = client
        .post("https://www.cindythink.com/graphql")
        .header("Content-Type", "application/json")
        .body(query)
        .send()
        .await?;

    if !resp.status().is_success() {
        anyhow::bail!("GraphQL request failed with status: {}", resp.status());
    }

    let body: GraphQLResponse = resp.json().await?;
    Ok(body.data.puzzles)
}
