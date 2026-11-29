-- Add up migration script here

-- pp ruleset is different from normal rulesets as variants are encoded
CREATE TYPE pp_ruleset AS ENUM ('osu', 'taiko', 'catch', 'maniaall', 'mania4k', 'mania7k');

CREATE TABLE IF NOT EXISTS pp_rankings (
    fetched_at TIMESTAMPTZ NOT NULL,
    user_id BIGINT NOT NULL,
    user_name VARCHAR NOT NULL,
    country_code VARCHAR NOT NULL,
    accuracy DOUBLE PRECISION NOT NULL,

    -- hit counts
    count_300 INTEGER NOT NULL,
    count_100 INTEGER NOT NULL,
    count_50 INTEGER NOT NULL,
    count_miss INTEGER NOT NULL,

    -- grade counts
    ss_count INTEGER NOT NULL,
    ssh_count INTEGER NOT NULL,
    s_count INTEGER NOT NULL,
    sh_count INTEGER NOT NULL,
    a_count INTEGER NOT NULL,

    -- other stats
    max_combo INTEGER NOT NULL,
    playcount INTEGER NOT NULL,
    playtime INTEGER NOT NULL,
    ranked_score BIGINT NOT NULL,
    replays_watched INTEGER NOT NULL,
    total_hits INTEGER NOT NULL,
    total_score BIGINT NOT NULL,

    mode pp_ruleset NOT NULL,
    rank INTEGER NOT NULL,
    pp DOUBLE PRECISION NOT NULL
);

SELECT create_hypertable('pp_rankings', by_range('fetched_at'), if_not_exists => TRUE);
