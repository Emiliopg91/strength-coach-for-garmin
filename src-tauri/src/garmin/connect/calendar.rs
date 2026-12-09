use chrono::{Datelike, Local, NaiveDate};
use futures_util::stream::{self, StreamExt, TryStreamExt};
use tauri_plugin_log::log::info;

use super::{ConnectClient, DOWNLOAD_CONCURRENCY, log_error, with_retry};
use crate::garmin::connect::{
    client::CalendarItem,
    errors::{ConnectError, Result},
};

const CALENDAR_RECENT_DAYS: u64 = 15;

/// Year and month (1-12) of every calendar page covering the days from `from` to `to`.
pub fn calendar_months(from: NaiveDate, to: NaiveDate) -> Vec<(u16, u8)> {
    let mut months = Vec::new();
    let (mut year, mut month) = (from.year(), from.month());
    while (year, month) <= (to.year(), to.month()) {
        months.push((year as u16, month as u8));
        (year, month) = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
    }
    months
}

/// Items of the page of `month` that fall between `from` and `to`. A page also holds days of the
/// adjacent months, which are left to their own pages so no item is listed twice.
pub fn calendar_page_items(
    page: Vec<CalendarItem>,
    year: u16,
    month: u8,
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<CalendarItem> {
    page.into_iter()
        .filter(|item| {
            item.date.year() == i32::from(year)
                && item.date.month() == u32::from(month)
                && (from..=to).contains(&item.date)
        })
        .collect()
}

impl ConnectClient {
    /// Lists the calendar items of the last `CALENDAR_RECENT_DAYS` days.
    pub async fn list_recent_calendar_items(&self) -> Result<Vec<CalendarItem>> {
        info!("Listing recent calendar items...");

        let client = self.api_client().await?;

        let to = Local::now().date_naive();
        let from = to - chrono::Days::new(CALENDAR_RECENT_DAYS);

        // The months are independent, so they are fetched at once, kept in order
        let pages: Vec<Vec<CalendarItem>> = stream::iter(calendar_months(from, to))
            .map(|(year, month)| {
                let client = &client;
                async move {
                    let page = with_retry(|| client.list_calendar_month(year, month))
                        .await
                        .map_err(|e| {
                            log_error("Error fetching calendar", ConnectError::FetchCalendar(e))
                        })?;
                    Ok::<_, ConnectError>(calendar_page_items(page, year, month, from, to))
                }
            })
            .buffered(DOWNLOAD_CONCURRENCY)
            .try_collect()
            .await?;
        let items: Vec<CalendarItem> = pages.into_iter().flatten().collect();
        info!("Listed {} calendar items.", items.len());

        Ok(items)
    }
}
