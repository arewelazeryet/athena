use std::time::Duration;

use mnemosyne::database::scores::BucketSize;
use serde::{Deserialize, Serialize};

/// Bucket mirror for [`CacheRefresh`].
///
/// `BucketSize` neither implements `Serialize` nor `Copy`, both of which the
/// jobs need, so this enum carries the same choice of range instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CachedBucket {
    Day,
    Week,
    Month,
}

impl From<CachedBucket> for BucketSize {
    fn from(bucket: CachedBucket) -> Self {
        match bucket {
            CachedBucket::Day => BucketSize::Day,
            CachedBucket::Week => BucketSize::Week,
            CachedBucket::Month => BucketSize::Month,
        }
    }
}

/// One cache-warming job per independently fetched piece of application data.
///
/// Each variant maps 1:1 to an existing cached [`AppState`] read method, so
/// handlers never duplicate fetching, SQL, or caching logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CacheRefresh {
    DayUserGraph,
    BothClientsHistory,
    CompleteHistory(CachedBucket),
    UniqueUsers(CachedBucket),
    UniqueScores(CachedBucket),
    DailyHistoricGraphs,
}

impl CacheRefresh {
    /// Every concrete refresh the scheduler must enqueue.
    pub fn all() -> [Self; 11] {
        use CachedBucket::{Day, Month, Week};

        [
            Self::DayUserGraph,
            Self::BothClientsHistory,
            Self::CompleteHistory(Day),
            Self::CompleteHistory(Week),
            Self::UniqueUsers(Day),
            Self::UniqueUsers(Week),
            Self::UniqueUsers(Month),
            Self::UniqueScores(Day),
            Self::UniqueScores(Week),
            Self::UniqueScores(Month),
            Self::DailyHistoricGraphs,
        ]
    }

    /// Descriptive name used for the Apalis task type and log fields.
    pub fn name(&self) -> &'static str {
        match self {
            Self::DayUserGraph => "day-user-graph",
            Self::BothClientsHistory => "both-clients-history",
            Self::CompleteHistory(CachedBucket::Day) => "complete-history-day",
            Self::CompleteHistory(CachedBucket::Week) => "complete-history-week",
            Self::CompleteHistory(CachedBucket::Month) => "complete-history-month",
            Self::UniqueUsers(CachedBucket::Day) => "unique-users-day",
            Self::UniqueUsers(CachedBucket::Week) => "unique-users-week",
            Self::UniqueUsers(CachedBucket::Month) => "unique-users-month",
            Self::UniqueScores(CachedBucket::Day) => "unique-scores-day",
            Self::UniqueScores(CachedBucket::Week) => "unique-scores-week",
            Self::UniqueScores(CachedBucket::Month) => "unique-scores-month",
            Self::DailyHistoricGraphs => "daily-historic-graphs",
        }
    }

    /// Per-query timeouts
    pub fn interval(&self) -> Duration {
        const MINUTE: u64 = 60;
        const HOUR: u64 = 60 * MINUTE;

        let seconds = match self {
            Self::DayUserGraph | Self::BothClientsHistory => 150,
            Self::CompleteHistory(_) | Self::DailyHistoricGraphs => 6 * HOUR,
            Self::UniqueUsers(_) | Self::UniqueScores(_) => 12 * HOUR,
        };

        Duration::from_secs(seconds)
    }
}
