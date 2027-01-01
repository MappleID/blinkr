use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

use super::*;

static SCANS: AtomicUsize = AtomicUsize::new(0);
static RELEASE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn entry(name: &str) -> AppEntry {
    AppEntry {
        name: name.to_owned(),
        path: format!("{name}.lnk").into(),
    }
}

fn wait(rescan: &mut Rescan) -> Option<Vec<AppEntry>> {
    let end = Instant::now() + Duration::from_secs(30);
    while rescan.running.is_some() && Instant::now() < end {
        if let Some(apps) = rescan.take() {
            return Some(apps);
        }
        thread::yield_now();
    }
    None
}

#[test]
fn runs_one_scan_at_a_time_and_again_afterwards() {
    let mut rescan = Rescan {
        scan: || {
            SCANS.fetch_add(1, Ordering::SeqCst);
            drop(RELEASE.lock());
            Ok(vec![entry("a")])
        },
        ..Rescan::default()
    };
    let ctx = egui::Context::default();
    let held = RELEASE.lock().unwrap();
    rescan.start(&ctx);
    rescan.start(&ctx);
    assert_eq!(rescan.take(), None);
    drop(held);
    assert_eq!(wait(&mut rescan), Some(vec![entry("a")]));
    assert_eq!(SCANS.load(Ordering::SeqCst), 1);
    rescan.start(&ctx);
    assert!(wait(&mut rescan).is_some());
    assert_eq!(SCANS.load(Ordering::SeqCst), 2);
}

#[test]
fn a_failed_scan_reports_why_and_allows_another() {
    let mut rescan = Rescan {
        scan: || Err(AppError::NoStartMenu),
        ..Rescan::default()
    };
    rescan.start(&egui::Context::default());
    assert_eq!(wait(&mut rescan), None);
    assert!(matches!(rescan.error, Some(AppError::NoStartMenu)));
    assert!(rescan.running.is_none());
}

#[test]
fn only_unknown_paths_are_new() {
    let old = [entry("a"), entry("b")];
    let new = [entry("b"), entry("c")];
    assert_eq!(new_paths(&old, &new), [PathBuf::from("c.lnk")]);
    assert!(new_paths(&old, &old).is_empty());
}
