use em_filter::{async_trait, AgentConfig, EmFilterError, Filter, FilterRunner};
use serde_json::{json, Value};

struct AleParserAgent;

#[async_trait]
impl Filter for AleParserAgent {
    async fn handle(&mut self, body: &str) -> Result<Value, EmFilterError> {
        tracing::info!(len = body.len(), "parsing aleph source");
        let tree = aleparser::parse(body.to_string());
        let tree_val = serde_json::to_value(&tree)?;
        Ok(json!([{
            "type": "aleph_tree",
            "properties": {
                "source_language": "aleph",
                "tree": tree_val
            }
        }]))
    }

    fn capabilities(&self) -> Vec<String> {
        vec!["parser".into(), "aleph".into()]
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    FilterRunner::new("em_ale_parser", AleParserAgent, AgentConfig::default())
        .run()
        .await
        .unwrap();
}
