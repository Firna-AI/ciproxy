ALTER TABLE organizations
    ADD COLUMN public_repositories BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN public_placement TEXT NOT NULL DEFAULT 'boat'
        CHECK (public_placement IN ('boat', 'machines'));

ALTER TABLE scale_sets
    ADD COLUMN pool TEXT NOT NULL DEFAULT 'private'
        CHECK (pool IN ('private', 'public'));
ALTER TABLE scale_sets DROP CONSTRAINT scale_sets_organization_id_label_id_key;
ALTER TABLE scale_sets ADD CONSTRAINT scale_sets_organization_id_label_id_pool_key
    UNIQUE (organization_id, label_id, pool);
