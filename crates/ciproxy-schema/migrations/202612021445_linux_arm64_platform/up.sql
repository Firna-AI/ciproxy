ALTER TABLE labels
    DROP CONSTRAINT labels_platform_check,
    ADD CONSTRAINT labels_platform_check
        CHECK (platform IN ('linux_x64', 'linux_arm64', 'macos_arm64'));

ALTER TABLE machines
    DROP CONSTRAINT machines_platform_check,
    ADD CONSTRAINT machines_platform_check
        CHECK (platform IN ('linux_x64', 'linux_arm64', 'macos_arm64'));
