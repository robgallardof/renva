use renva_core_codec::{
    compute_hashes, decode_jwt_offline, inspect_unicode, transform_text, CodecDirection, CodecKind,
};
use renva_core_convert::{convert_file, UniversalConvertOptions};
use renva_core_domain::{detect_file_kind, FileKind};
use renva_core_image::{
    convert_image, inspect_image_metadata, CompressionMode, ImageFormatTarget,
    ImageTransformOptions,
};
use renva_core_pdf::{
    decrypt_pdf, encrypt_pdf, extract_pdf_images, images_to_pdf, inspect_pdf, repair_pdf,
    split_pdf_all,
};

#[test]
fn end_to_end_pipeline_across_all_rust_crates() {
    let opts = UniversalConvertOptions::default();

    // 1. SVG -> PNG -> Inspect Metadata -> Super-Compress PNG -> Brotli -> Decompress
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128"><rect width="128" height="128" rx="24" fill="#0f1318"/><circle cx="64" cy="64" r="36" fill="#38bdf8"/></svg>"##;
    let png = convert_image(
        svg,
        &ImageTransformOptions {
            target_format: ImageFormatTarget::Png,
            compression_mode: CompressionMode::Lossless,
            ..Default::default()
        },
    )
    .unwrap();
    let meta = inspect_image_metadata(&png.bytes).unwrap();
    assert_eq!(meta.format, "PNG");
    assert_eq!((meta.width, meta.height), (256, 256));

    let super_png = convert_image(
        &png.bytes,
        &ImageTransformOptions {
            target_format: ImageFormatTarget::Png,
            compression_mode: CompressionMode::Max,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(super_png.output_size <= png.output_size);

    let br = convert_file(&super_png.bytes, "logo.png", "br", &opts).unwrap();
    let restored = convert_file(&br.bytes, "logo.png.br", "bin", &opts).unwrap();
    assert_eq!(restored.bytes, super_png.bytes);

    // 2. Multi-page PDF -> Split All -> Extract Images -> Repair -> AES-128 Lock/Unlock
    let pdf = images_to_pdf(&[&png.bytes, &super_png.bytes]).unwrap();
    let split = split_pdf_all(&pdf).unwrap();
    assert_eq!(split.len(), 2);
    let imgs = extract_pdf_images(&pdf).unwrap();
    assert_eq!(imgs.len(), 2);
    let repaired = repair_pdf(&pdf).unwrap();
    assert_eq!(inspect_pdf(&repaired).unwrap().page_count, 2);

    let locked = encrypt_pdf(&repaired, "ultra-secret", None).unwrap();
    assert!(inspect_pdf(&locked).unwrap().encrypted);
    let unlocked = decrypt_pdf(&locked, "ultra-secret").unwrap();
    assert!(!inspect_pdf(&unlocked).unwrap().encrypted);

    // 3. ZIP -> TAR.BR -> ZIP round-trip
    let zip = convert_file(b"name,val\nRenva,100\n", "data.csv", "zip", &opts).unwrap();
    let tar_br = convert_file(&zip.bytes, "data.zip", "tar.br", &opts).unwrap();
    let back_zip = convert_file(&tar_br.bytes, "data.tar.br", "zip", &opts).unwrap();
    assert_eq!(
        detect_file_kind(&back_zip.bytes, Some("out.zip")).kind,
        FileKind::Zip
    );

    // 4. Full Codec + Multi-Hash + JWT + Unicode Inspector
    let b64 = transform_text("Renva 🚀 café", CodecKind::Base64, CodecDirection::Encode).unwrap();
    let dec = transform_text(&b64, CodecKind::Base64, CodecDirection::Decode).unwrap();
    assert_eq!(dec, "Renva 🚀 café");

    let hashes = compute_hashes(&unlocked);
    assert_eq!(hashes.sha256.len(), 64);
    assert_eq!(hashes.sha512.len(), 128);
    assert_eq!(inspect_unicode("🚀")[0].code_point, "U+1F680");

    let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJ1c2VyIjoicmVudmEifQ.abc";
    assert!(decode_jwt_offline(jwt)
        .unwrap()
        .payload_json
        .contains("renva"));
}
