use inkvault_core::{
    SourceOffset, Utf16Offset,
    document::{CoordinateMapper, EditorAdapter},
};

#[test]
fn maps_utf8_bytes_to_document_utf16_units_without_loss() {
    let editor = EditorAdapter::new("a😀ж\n東京");
    let mapper = CoordinateMapper::new(&editor);

    assert_eq!(
        mapper.source_to_utf16(SourceOffset(0)).expect("start"),
        Utf16Offset(0)
    );
    assert_eq!(
        mapper
            .source_to_utf16(SourceOffset(1))
            .expect("after ascii"),
        Utf16Offset(1)
    );
    assert_eq!(
        mapper
            .source_to_utf16(SourceOffset(5))
            .expect("after emoji"),
        Utf16Offset(3)
    );
    assert_eq!(
        mapper
            .source_to_utf16(SourceOffset(7))
            .expect("after cyrillic"),
        Utf16Offset(4)
    );

    assert_eq!(
        mapper
            .utf16_to_source(Utf16Offset(3))
            .expect("emoji boundary"),
        SourceOffset(5)
    );
    assert_eq!(
        mapper
            .utf16_to_source(Utf16Offset(4))
            .expect("cyrillic boundary"),
        SourceOffset(7)
    );
}

#[test]
fn maps_source_offset_to_tree_sitter_byte_point() {
    let editor = EditorAdapter::new("αβ\nxyz");
    let mapper = CoordinateMapper::new(&editor);
    let point = mapper.source_to_point(SourceOffset(6)).expect("point at y");

    assert_eq!(point.row, 1);
    assert_eq!(point.byte_column, 1);
}

#[test]
fn rejects_non_boundary_source_offsets_and_out_of_range_utf16() {
    let editor = EditorAdapter::new("😀");
    let mapper = CoordinateMapper::new(&editor);

    assert!(mapper.source_to_utf16(SourceOffset(1)).is_err());
    assert!(mapper.utf16_to_source(Utf16Offset(1)).is_err());
    assert!(mapper.utf16_to_source(Utf16Offset(3)).is_err());
}

#[test]
fn utf16_roundtrip_handles_zwj_emoji_and_japanese() {
    let text = "A👩‍💻東京";
    let editor = EditorAdapter::new(text);
    let mapper = CoordinateMapper::new(&editor);

    for source in text
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(text.len()))
    {
        let utf16 = mapper
            .source_to_utf16(SourceOffset(source))
            .expect("valid source boundary maps to UTF-16");
        assert_eq!(
            mapper
                .utf16_to_source(utf16)
                .expect("UTF-16 boundary maps back to source"),
            SourceOffset(source)
        );
    }
}
