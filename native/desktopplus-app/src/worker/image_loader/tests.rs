use super::*;

fn request(name: &str, visible: bool) -> ImageRequest {
    ImageRequest {
        generation: 0,
        gate: Arc::new(AtomicU64::new(0)),
        path: name.into(),
        modified: 0,
        spec: shell::ImageSpec {
            edge: 48,
            height: 48,
            thumbnail: false,
        },
        visible,
    }
}

#[test]
fn newest_visible_images_overtake_old_scrolls_and_prefetch() {
    let mut queue = Queue::default();
    queue.push(request("prefetch", false));
    queue.push(request("old viewport", true));
    queue.push(request("new viewport", true));
    assert_eq!(queue.pop().unwrap().path, Path::new("new viewport"));
    assert_eq!(queue.pop().unwrap().path, Path::new("old viewport"));
    assert_eq!(queue.pop().unwrap().path, Path::new("prefetch"));
    assert!(queue.pop().is_none());
}

#[test]
fn scrolling_into_prefetch_promotes_it_without_duplicate_extraction() {
    let mut queue = Queue::default();
    queue.push(request("other", false));
    queue.push(request("newly visible", false));
    queue.push(request("newly visible", true));
    assert_eq!(queue.pop().unwrap().path, Path::new("newly visible"));
    // Painting again while a provider is still running must not duplicate it.
    queue.push(request("newly visible", true));
    assert_eq!(queue.pop().unwrap().path, Path::new("other"));
    assert!(queue.pop().is_none());
}

#[test]
fn a_slow_provider_does_not_block_other_visible_images() {
    let (outputs, results) = mpsc::channel();
    let (entered, started) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let loader = ImageLoader::start(0, outputs, move |path, _| {
        if path == Path::new("slow") {
            entered.send(()).unwrap();
            // The timeout also makes failure cleanup bounded if an assertion
            // fails before the test releases this simulated shell provider.
            let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(5));
        }
        None
    });
    loader.request(request("slow", true));
    started.recv_timeout(Duration::from_secs(3)).unwrap();
    loader.request(request("fast", true));
    assert!(
        matches!(results.recv_timeout(Duration::from_secs(3)).unwrap(),
        Output::Image { path, cancelled: false, .. } if path == Path::new("fast"))
    );
    release.send(()).unwrap();
    assert!(
        matches!(results.recv_timeout(Duration::from_secs(3)).unwrap(),
        Output::Image { path, .. } if path == Path::new("slow"))
    );
}

#[test]
fn cancelled_tab_requests_release_pending_slots_without_calling_the_provider() {
    let (outputs, results) = mpsc::channel();
    let calls = Arc::new(AtomicU64::new(0));
    let called = calls.clone();
    let loader = ImageLoader::start(0, outputs, move |_, _| {
        called.fetch_add(1, Ordering::Relaxed);
        None
    });
    let stale = request("old tab", true);
    stale.gate.store(1, Ordering::Relaxed);
    loader.request(stale);
    assert!(matches!(
        results.recv_timeout(Duration::from_secs(3)).unwrap(),
        Output::Image {
            cancelled: true,
            bitmap: None,
            ..
        }
    ));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
}

/// An icon file with a red 16 pixel image and a green 256 pixel image, so that
/// the loaded color shows which resolution was used.
fn two_color_icon() -> Vec<u8> {
    let image = |edge: u32, color: [u8; 4]| {
        let mut data = Vec::new();
        for value in [40, edge, edge * 2] {
            data.extend(value.to_le_bytes());
        }
        data.extend(1u16.to_le_bytes());
        data.extend(32u16.to_le_bytes());
        data.extend([0; 24]);
        data.extend(color.repeat((edge * edge) as usize));
        data.extend(vec![0; (edge.div_ceil(32) * 4 * edge) as usize]);
        data
    };
    let images = [
        (16u8, image(16, [0, 0, 255, 255])),
        (0u8, image(256, [90, 180, 40, 255])),
    ];
    let mut file = vec![0, 0, 1, 0, 2, 0];
    let mut offset = 6 + 16 * images.len() as u32;
    for (edge, data) in &images {
        file.extend([*edge, *edge, 0, 0, 1, 0, 32, 0]);
        file.extend((data.len() as u32).to_le_bytes());
        file.extend(offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in images {
        file.extend(data);
    }
    file
}

#[test]
fn internet_shortcuts_always_load_their_own_high_resolution_icon() {
    use windows_sys::Win32::Graphics::Gdi::*;
    // Icon sizes from 100% to 200% zoom.
    const EDGES: [i32; 3] = [40, 48, 96];
    let directory = std::env::temp_dir().join(crate::model::new_id());
    std::fs::create_dir_all(&directory).unwrap();
    let icon = directory.join("original.ico");
    std::fs::write(&icon, two_color_icon()).unwrap();
    let (outputs, results) = mpsc::channel();
    let loader = ImageLoader::new(0, outputs);
    let count = 60;
    for index in 0..count {
        let path = directory.join(format!("{index:02} Game.url"));
        std::fs::write(
            &path,
            format!(
                "[InternetShortcut]\r\nURL=https://example.invalid/{index}\r\nIconFile={}\r\nIconIndex=0\r\n",
                icon.display()
            ),
        )
        .unwrap();
        let mut image = request(path.to_str().unwrap(), true);
        image.spec.edge = EDGES[index % EDGES.len()];
        image.spec.height = image.spec.edge;
        loader.request(image);
    }
    let mut wrong = Vec::new();
    for _ in 0..count {
        let Output::Image { path, bitmap, .. } =
            results.recv_timeout(Duration::from_secs(20)).unwrap()
        else {
            panic!("Unexpected output");
        };
        let center = bitmap.map(|bitmap| unsafe {
            let mut section = DIBSECTION::default();
            GetObjectW(
                bitmap.0 as _,
                std::mem::size_of::<DIBSECTION>() as i32,
                (&mut section as *mut DIBSECTION).cast(),
            );
            let edge = section.dsBm.bmWidth as usize;
            let color = *(section.dsBm.bmBits as *const u32).add(edge / 2 * edge + edge / 2);
            (color, edge)
        });
        if center.map(|center| center.0) != Some(0xff28_b45a) {
            wrong.push(format!(
                "{}: {center:08x?}",
                path.file_name().unwrap().to_string_lossy()
            ));
        }
    }
    drop(loader);
    std::fs::remove_dir_all(directory).unwrap();
    assert!(
        wrong.is_empty(),
        "{} of {count} icons are wrong: {}",
        wrong.len(),
        wrong.join(", ")
    );
}
