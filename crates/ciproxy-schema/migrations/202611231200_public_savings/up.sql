ALTER TABLE metering_daily_sizes
    ADD COLUMN public_starts BIGINT NOT NULL DEFAULT 0;
