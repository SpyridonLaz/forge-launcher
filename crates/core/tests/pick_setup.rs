use suite_core::catalog::WINDOWS_SETUP_SUFFIX;
use suite_core::{AppEntry, AssetIssue, Repo, Rgb};

fn entry() -> AppEntry {
    AppEntry::from_repo(Repo { owner: "o".into(), name: "app".into() }, Rgb([1, 2, 3])).unwrap()
}

#[test]
fn setup_suffix_constant() {
    assert_eq!(WINDOWS_SETUP_SUFFIX, "-win-x64-setup.exe");
}

#[test]
fn pick_setup_finds_the_single_setup() {
    assert_eq!(
        entry().pick_setup(["app-1.0.0-win-x64.zip", "app-1.0.0-win-x64-setup.exe", "SHA256SUMS.txt"]),
        Ok(Some("app-1.0.0-win-x64-setup.exe".into()))
    );
}

#[test]
fn pick_setup_is_none_without_a_setup() {
    for names in [vec![], vec!["app-win-x64.zip", "SHA256SUMS.txt", "app-win-x64.exe", "app-win-x86-setup.exe"]] {
        assert_eq!(entry().pick_setup(names), Ok(None));
    }
}

#[test]
fn pick_setup_is_case_insensitive_and_keeps_the_original_case() {
    assert_eq!(entry().pick_setup(["App-WIN-X64-SETUP.EXE"]), Ok(Some("App-WIN-X64-SETUP.EXE".into())));
}

#[test]
fn pick_setup_with_several_is_ambiguous_listing_all() {
    assert_eq!(
        entry().pick_setup(["a-win-x64-setup.exe", "x.txt", "b-win-x64-setup.exe"]),
        Err(AssetIssue::Ambiguous(vec!["a-win-x64-setup.exe".into(), "b-win-x64-setup.exe".into()]))
    );
}

#[test]
fn pick_setup_needs_the_suffix_at_the_end() {
    assert_eq!(entry().pick_setup(["app-win-x64-setup.exe.sig", "app-win-x64-setup.exe.blockmap"]), Ok(None));
}

#[test]
fn pick_asset_never_matches_a_setup() {
    assert_eq!(
        entry().pick_asset(&semver::Version::new(1, 0, 0), ["app-win-x64-setup.exe"]),
        Err(AssetIssue::NoWindowsPackage)
    );
}

#[test]
fn pick_asset_still_finds_the_zip_next_to_a_setup() {
    assert_eq!(
        entry().pick_asset(&semver::Version::new(1, 0, 0), ["app-win-x64-setup.exe", "app-win-x64.zip"]),
        Ok("app-win-x64.zip".into())
    );
}

fn package(names: &[&str]) -> Result<String, AssetIssue> {
    entry().pick_package(&semver::Version::new(1, 0, 0), names.iter().copied())
}

#[test]
fn pick_package_takes_a_setup_only_release() {
    assert_eq!(package(&["app-win-x64-setup.exe", "SHA256SUMS.txt"]), Ok("app-win-x64-setup.exe".into()));
}

#[test]
fn pick_package_prefers_the_setup_over_the_zip_in_any_order() {
    for names in [["app-win-x64.zip", "app-win-x64-setup.exe"], ["app-win-x64-setup.exe", "app-win-x64.zip"]] {
        assert_eq!(package(&names), Ok("app-win-x64-setup.exe".into()), "{names:?}");
    }
}

#[test]
fn pick_package_falls_back_to_the_zip_without_a_setup() {
    assert_eq!(package(&["app-win-x64.zip", "SHA256SUMS.txt"]), Ok("app-win-x64.zip".into()));
}

#[test]
fn pick_package_setup_suffix_ignores_case_and_keeps_the_name() {
    assert_eq!(package(&["app-win-x64.zip", "App-WIN-X64-Setup.EXE"]), Ok("App-WIN-X64-Setup.EXE".into()));
}

#[test]
fn pick_package_with_two_setups_is_ambiguous_even_with_a_valid_zip() {
    assert_eq!(
        package(&["a-win-x64-setup.exe", "app-win-x64.zip", "b-win-x64-setup.exe"]),
        Err(AssetIssue::Ambiguous(vec!["a-win-x64-setup.exe".into(), "b-win-x64-setup.exe".into()]))
    );
}

#[test]
fn pick_package_with_neither_is_no_windows_package() {
    assert_eq!(package(&[]), Err(AssetIssue::NoWindowsPackage));
    assert_eq!(package(&["app-linux.tar.gz", "app-win-x64.exe", "SHA256SUMS.txt"]), Err(AssetIssue::NoWindowsPackage));
}

#[test]
fn pick_package_with_several_zips_and_no_setup_is_ambiguous() {
    assert_eq!(
        package(&["a-win-x64.zip", "b-win-x64.zip"]),
        Err(AssetIssue::Ambiguous(vec!["a-win-x64.zip".into(), "b-win-x64.zip".into()]))
    );
}

#[test]
fn pick_package_setup_resolves_several_zips() {
    assert_eq!(
        package(&["a-win-x64.zip", "b-win-x64.zip", "app-win-x64-setup.exe"]),
        Ok("app-win-x64-setup.exe".into())
    );
}

#[test]
fn pick_package_setup_wins_over_asset_pattern() {
    let mut app = entry();
    app.asset_pattern = Some("{id}-{version}.zip".into());
    let v = semver::Version::new(1, 0, 0);
    let zip = format!("{}-1.0.0.zip", app.id);
    assert_eq!(app.pick_package(&v, [zip.as_str(), "x-win-x64-setup.exe"]), Ok("x-win-x64-setup.exe".into()));
    assert_eq!(app.pick_package(&v, ["x-win-x64-setup.exe"]), Ok("x-win-x64-setup.exe".into()));
    assert_eq!(app.pick_package(&v, [zip.as_str()]), Ok(zip.clone()));
    assert_eq!(app.pick_package(&v, []), Err(AssetIssue::Missing(zip)));
}
