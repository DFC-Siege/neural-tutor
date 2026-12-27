ALTER TABLE media DROP CONSTRAINT media_check;
ALTER TABLE media ADD CONSTRAINT media_image_data_check
    CHECK ((content ->> 'kind' IN ('image', 'question_image')) = (image_data IS NOT NULL));
