use tauri_plugin_log::log::info;

use crate::garmin::connect::{ConnectClient, log_error, with_retry};
use crate::{
    dao::body::composition::BodyComposition,
    garmin::connect::{
        client::{GarminClient, WeightEntry, WeightRange},
        errors::{ConnectError, Result},
    },
};

const WEIGHT_CHUNK_MONTHS: u32 = 12;
const WEIGHT_EMPTY_CHUNKS_STOP: u32 = 2;

impl ConnectClient {
    pub async fn list_weight(&self, from: Option<u32>) -> Result<Vec<BodyComposition>> {
        info!("Listing weight entries...");

        let client = self.api_client().await?;
        let end_date = chrono::Local::now().date_naive();

        let entries = match from {
            Some(from) => {
                let start_date = chrono::DateTime::from_timestamp(from as i64, 0)
                    .ok_or_else(|| {
                        log_error(
                            "Error parsing start timestamp",
                            ConnectError::InvalidTimestamp(from),
                        )
                    })?
                    .with_timezone(&chrono::Local)
                    .date_naive();
                Self::fetch_weight_range(&client, start_date, end_date).await?
            }
            None => {
                // No start date: walk back year by year until history runs dry
                let mut entries = Vec::new();
                let mut chunk_end = end_date;
                let mut empty_chunks = 0;
                while empty_chunks < WEIGHT_EMPTY_CHUNKS_STOP {
                    let chunk_start = chunk_end
                        .checked_sub_months(chrono::Months::new(WEIGHT_CHUNK_MONTHS))
                        .and_then(|d| d.succ_opt())
                        .unwrap_or(chrono::NaiveDate::MIN);
                    let chunk = Self::fetch_weight_range(&client, chunk_start, chunk_end).await?;
                    if chunk.is_empty() {
                        empty_chunks += 1;
                    } else {
                        empty_chunks = 0;
                        entries.extend(chunk);
                    }
                    let Some(prev) = chunk_start.pred_opt() else {
                        break;
                    };
                    chunk_end = prev;
                }
                entries
            }
        };

        let metrics: Vec<BodyComposition> = entries
            .iter()
            .filter_map(|w| BodyComposition::try_from(w).ok())
            .collect();
        info!(
            "Listed {} weight entries ({} valid).",
            entries.len(),
            metrics.len()
        );

        Ok(metrics)
    }

    async fn fetch_weight_range(
        client: &GarminClient,
        start_date: chrono::NaiveDate,
        end_date: chrono::NaiveDate,
    ) -> Result<Vec<WeightEntry>> {
        let path = format!(
            "/weight-service/weight/dateRange?startDate={}&endDate={}",
            start_date.format("%Y-%m-%d"),
            end_date.format("%Y-%m-%d")
        );
        let result: WeightRange = with_retry(|| client.get_json(&path))
            .await
            .map_err(|e| log_error("Error fetching weight", ConnectError::FetchWeight(e)))?;

        Ok(result.date_weight_list)
    }
}
