DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM scale_sets WHERE pool = 'public') THEN
        RAISE EXCEPTION 'public-pool scale sets exist; rollback made no changes';
    END IF;
END;
$$;

ALTER TABLE scale_sets DROP CONSTRAINT scale_sets_organization_id_label_id_pool_key;
ALTER TABLE scale_sets ADD CONSTRAINT scale_sets_organization_id_label_id_key
    UNIQUE (organization_id, label_id);
ALTER TABLE scale_sets DROP COLUMN pool;

ALTER TABLE organizations
    DROP COLUMN public_placement,
    DROP COLUMN public_repositories;
