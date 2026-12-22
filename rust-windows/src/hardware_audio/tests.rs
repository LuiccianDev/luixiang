    use super::*;

    #[test]
    fn computes_cpu_percentage_accurately_from_system_times() {
        let prev = CpuTimesSample {
            idle: 1000,
            kernel: 1200,
            user: 200,
        };
        let curr = CpuTimesSample {
            idle: 1300,   // +300 idle
            kernel: 1450, // +250 kernel (includes idle in Win32) -> 250 + 250 = 500 total
            user: 450,    // +250 user
        };
        assert_eq!(compute_cpu_usage_percent(prev, curr), 40);
        assert_eq!(compute_cpu_usage_percent(curr, curr), 0);
    }

    #[test]
    fn classifies_known_windows_audio_apps() {
        assert_eq!(classify_audio_session_app("Spotify"), ("Spotify", "#1DB954", "music"));
        assert_eq!(classify_audio_session_app("Discord"), ("Discord", "#818CF8", "call"));
        assert_eq!(classify_audio_session_app("msedge"), ("Edge", "#38BDF8", "browser"));
    }

    #[test]
    fn aggregates_duplicate_wasapi_sessions_and_sorts_active_first() {
        let aggregated = aggregate_wasapi_app_sessions(vec![
            RawWasapiAppSession {
                pid: 101,
                exe_lower: "msedge".to_string(),
                display_name: "Edge".to_string(),
                accent: "#38BDF8".to_string(),
                glyph: "browser".to_string(),
                volume: 95,
                muted: true,
                is_active: false,
            },
            RawWasapiAppSession {
                pid: 102,
                exe_lower: "msedge".to_string(),
                display_name: "Edge".to_string(),
                accent: "#38BDF8".to_string(),
                glyph: "browser".to_string(),
                volume: 62,
                muted: false,
                is_active: true,
            },
            RawWasapiAppSession {
                pid: 201,
                exe_lower: "spotify".to_string(),
                display_name: "Spotify".to_string(),
                accent: "#1DB954".to_string(),
                glyph: "music".to_string(),
                volume: 80,
                muted: true,
                is_active: false,
            },
            RawWasapiAppSession {
                pid: 301,
                exe_lower: "discord".to_string(),
                display_name: "Discord".to_string(),
                accent: "#818CF8".to_string(),
                glyph: "call".to_string(),
                volume: 70,
                muted: false,
                is_active: true,
            },
        ]);

        assert_eq!(aggregated.len(), 3);
        // Active sorted alphabetically: Discord, Edge; then inactive: Spotify
        assert_eq!(aggregated[0].id, "app:discord");
        assert_eq!(aggregated[1].id, "app:msedge");
        assert_eq!(aggregated[1].pid, 102);
        // Active Edge session (62) beats inactive Edge session (95)
        assert_eq!(aggregated[1].volume, 62);
        // Only muted when ALL sessions in group are muted
        assert!(!aggregated[1].muted);

        assert_eq!(aggregated[2].id, "app:spotify");
        assert!(aggregated[2].muted);
        assert_eq!(aggregated[2].volume, 80);
    }

    #[test]
    fn normalizes_and_denormalizes_ddc_brightness_ranges() {
        assert_eq!(normalize_ddc_brightness(0, 50, 100), 50);
        assert_eq!(normalize_ddc_brightness(20, 60, 100), 50);
        assert_eq!(normalize_ddc_brightness(20, 10, 100), 0);
        assert_eq!(normalize_ddc_brightness(20, 120, 100), 100);
        assert_eq!(normalize_ddc_brightness(50, 50, 50), 0);

        assert_eq!(denormalize_ddc_brightness(0, 100, 50), 50);
        assert_eq!(denormalize_ddc_brightness(20, 100, 50), 60);
        assert_eq!(denormalize_ddc_brightness(20, 100, 150), 100);
        assert_eq!(denormalize_ddc_brightness(40, 40, 75), 40);
    }

    #[test]
    fn filters_ddc_capable_monitors_and_invalidates_cache_on_topology_change() {
        assert_eq!(
            filter_capable_ddc_monitors(&[(101, false), (202, true), (303, false), (404, true)]),
            vec![202, 404]
        );
        assert!(filter_capable_ddc_monitors(&[(101, false), (303, false)]).is_empty());

        assert!(!should_refresh_ddc_cache(&[101, 202], &[101, 202]));
        assert!(should_refresh_ddc_cache(&[101, 202], &[101, 202, 303]));
        assert!(should_refresh_ddc_cache(&[101, 202], &[101, 999]));
        assert!(should_refresh_ddc_cache(&[], &[101]));
    }

    #[test]
    fn caches_brightness_backend_per_topology_and_skips_failed_probes() {
        let mut cache: Option<CachedBrightnessBackend> = None;
        let mut wmi_calls = 0usize;
        let mut ddc_calls = 0usize;

        // 1) Desktop topology where WMI fails and DDC/CI succeeds -> caches DdcCi
        let dto1 = resolve_cached_brightness_backend(
            &mut cache,
            &[101, 202],
            false,
            || {
                wmi_calls += 1;
                None
            },
            || {
                ddc_calls += 1;
                Some(65)
            },
        );
        assert_eq!(dto1.backend, "ddc_ci");
        assert_eq!(dto1.percent, 65);
        assert!(dto1.supported);
        assert_eq!((wmi_calls, ddc_calls), (1, 1));

        // 2) Same topology -> skips WMI completely and queries DDC/CI directly
        let dto2 = resolve_cached_brightness_backend(
            &mut cache,
            &[101, 202],
            false,
            || {
                wmi_calls += 1;
                None
            },
            || {
                ddc_calls += 1;
                Some(72)
            },
        );
        assert_eq!(dto2.backend, "ddc_ci");
        assert_eq!(dto2.percent, 72);
        assert_eq!((wmi_calls, ddc_calls), (1, 2));

        // 3) Topology changes to unsupported monitor -> re-probes once and caches Unsupported
        let dto3 = resolve_cached_brightness_backend(
            &mut cache,
            &[303],
            false,
            || {
                wmi_calls += 1;
                None
            },
            || {
                ddc_calls += 1;
                None
            },
        );
        assert_eq!(dto3.backend, "unsupported");
        assert!(!dto3.supported);
        assert_eq!((wmi_calls, ddc_calls), (2, 3));

        // 4) Subsequent calls on unsupported topology invoke neither WMI nor DDC/CI
        let dto4 = resolve_cached_brightness_backend(
            &mut cache,
            &[303],
            false,
            || {
                wmi_calls += 1;
                Some(50)
            },
            || {
                ddc_calls += 1;
                Some(50)
            },
        );
        assert_eq!(dto4.backend, "unsupported");
        assert!(!dto4.supported);
        assert_eq!((wmi_calls, ddc_calls), (2, 3));

        // 5) force_refresh bypasses cached Unsupported and detects WMI
        let dto5 = resolve_cached_brightness_backend(
            &mut cache,
            &[303],
            true,
            || {
                wmi_calls += 1;
                Some(88)
            },
            || {
                ddc_calls += 1;
                None
            },
        );
        assert_eq!(dto5.backend, "wmi");
        assert_eq!(dto5.percent, 88);
        assert_eq!((wmi_calls, ddc_calls), (3, 3));
    }

    #[test]
    fn pid_exe_cache_reuses_entries_until_ttl_expires() {
        use std::time::{Duration, Instant};

        let mut cache = PidExeCache::new(Duration::from_secs(30));
        let t0 = Instant::now();
        let mut resolver_calls = 0usize;

        let name1 = cache.get_or_resolve(4242, t0, |_| {
            resolver_calls += 1;
            Some("Spotify".to_string())
        });
        assert_eq!(name1, "Spotify");
        assert_eq!(resolver_calls, 1);

        // Within TTL -> returns cached value without invoking resolver
        let name2 = cache.get_or_resolve(4242, t0 + Duration::from_secs(10), |_| {
            resolver_calls += 1;
            Some("Other".to_string())
        });
        assert_eq!(name2, "Spotify");
        assert_eq!(resolver_calls, 1);

        // Past TTL -> re-resolves
        let name3 = cache.get_or_resolve(4242, t0 + Duration::from_secs(31), |_| {
            resolver_calls += 1;
            Some("SpotifyNew".to_string())
        });
        assert_eq!(name3, "SpotifyNew");
        assert_eq!(resolver_calls, 2);

        // Fallback when process name cannot be resolved
        let fallback = cache.get_or_resolve(9999, t0 + Duration::from_secs(31), |_| None);
        assert_eq!(fallback, "PID 9999");
    }

    #[test]
    fn resolves_brightness_target_selection_respecting_unsupported_monitors() {
        let monitors = vec![
            BrightnessMonitorDto {
                id: "wmi:DISPLAY\\LEN9059\\4&1_0".to_string(),
                name: "Pantalla integrada (LEN9059)".to_string(),
                device_name: "\\\\.\\DISPLAY1".to_string(),
                is_primary: true,
                supported: true,
                backend: "wmi".to_string(),
                percent: Some(53),
            },
            BrightnessMonitorDto {
                id: "unsupported:\\\\.\\DISPLAY2".to_string(),
                name: "S19D300".to_string(),
                device_name: "\\\\.\\DISPLAY2".to_string(),
                is_primary: false,
                supported: false,
                backend: "unsupported".to_string(),
                percent: None,
            },
            BrightnessMonitorDto {
                id: "ddc:\\\\.\\DISPLAY3".to_string(),
                name: "Dell U2723QE".to_string(),
                device_name: "\\\\.\\DISPLAY3".to_string(),
                is_primary: false,
                supported: true,
                backend: "ddc_ci".to_string(),
                percent: Some(70),
            },
        ];

        assert_eq!(
            resolve_brightness_targets(&monitors, None),
            (true, vec!["\\\\.\\DISPLAY3".to_string()])
        );
        assert_eq!(
            resolve_brightness_targets(&monitors, Some(&["unsupported:\\\\.\\DISPLAY2".to_string()])),
            (false, Vec::new())
        );
        assert_eq!(
            resolve_brightness_targets(&monitors, Some(&["wmi:DISPLAY\\LEN9059\\4&1_0".to_string()])),
            (true, Vec::new())
        );
        assert_eq!(
            resolve_brightness_targets(&monitors, Some(&["ddc:\\\\.\\DISPLAY3".to_string()])),
            (false, vec!["\\\\.\\DISPLAY3".to_string()])
        );
        assert_eq!(
            resolve_brightness_targets(&monitors, Some(&[])),
            (false, Vec::new())
        );

        assert_eq!(
            extract_monitor_hardware_stem("MONITOR\\LEN9059\\{4d36e96e}\\0001").as_deref(),
            Some("LEN9059")
        );
        assert_eq!(
            extract_monitor_hardware_stem("DISPLAY\\SAM0B34\\4&abc&0&UID1").as_deref(),
            Some("SAM0B34")
        );
    }

    #[cfg(windows)]
    #[test]
    fn probes_real_windows_brightness_monitor_list() {
        let monitors_fresh =
            list_brightness_monitors(true).expect("list_brightness_monitors(true)");
        let monitors_cached =
            list_brightness_monitors(false).expect("list_brightness_monitors(false)");

        assert_eq!(monitors_fresh.len(), monitors_cached.len());
        let mut seen_ids = std::collections::HashSet::new();
        for m in &monitors_fresh {
            assert!(seen_ids.insert(m.id.clone()), "duplicate monitor id: {}", m.id);
            assert!(matches!(m.backend.as_str(), "wmi" | "ddc_ci" | "unsupported"));
            assert_eq!(m.supported, m.percent.is_some());
            if let Some(pct) = m.percent {
                assert!(pct <= 100);
            }
            assert!(!m.name.trim().is_empty());
            assert!(!m.device_name.trim().is_empty());
        }
        eprintln!("[probe] brightness_monitors={monitors_fresh:#?}");
    }

    #[cfg(windows)]
    #[test]
    fn probes_real_windows_wasapi_and_brightness_non_mutating() {
        let sessions = list_wasapi_sessions().expect("list_wasapi_sessions");
        let mut seen_ids = std::collections::HashSet::new();
        for s in &sessions {
            assert!(seen_ids.insert(s.id.clone()), "duplicate session id: {}", s.id);
            assert!(s.volume <= 100);
            if s.channel == "output" {
                assert!(s.id == "master" || s.id.starts_with("app:"));
            } else {
                assert_eq!(s.channel, "input");
                assert!(s.id == "mic" || s.id.starts_with("mic-dev:"));
                assert!(!s.name.trim().is_empty());
            }
        }

        let brightness = get_display_brightness().expect("get_display_brightness");
        assert!(matches!(brightness.backend.as_str(), "wmi" | "ddc_ci" | "unsupported"));
        assert!(brightness.percent <= 100);
        eprintln!(
            "[probe] wasapi_sessions={} brightness={:?}",
            sessions.len(),
            brightness
        );
    }

    #[cfg(windows)]
    #[test]
    fn probes_real_windows_wmi_brightness_roundtrip_same_value() {
        let cur = get_display_brightness().expect("get_display_brightness");
        if cur.supported {
            let res = set_display_brightness(cur.percent).expect("set_display_brightness");
            assert!(res.supported);
            assert_eq!(res.percent, cur.percent);
            assert_eq!(res.backend, cur.backend);
            eprintln!("[probe] brightness roundtrip cur={cur:?} res={res:?}");
        } else {
            eprintln!("[probe] brightness roundtrip skipped: brightness unsupported on this host");
        }
    }

    #[test]
    fn validates_wallpaper_data_urls_and_sanitizes_stems() {
        use base64::Engine as _;

        let sample = base64::engine::general_purpose::STANDARD.encode(b"fake-image-bytes");
        let (ext_png, bytes_png) =
            parse_wallpaper_data_url(&format!("data:image/png;base64,{sample}"))
                .expect("valid png data url");
        assert_eq!(ext_png, "png");
        assert_eq!(bytes_png, b"fake-image-bytes");

        let (ext_jpeg, _) =
            parse_wallpaper_data_url(&format!("DATA:IMAGE/JPEG;base64,{sample}"))
                .expect("valid jpeg data url");
        assert_eq!(ext_jpeg, "jpg");

        let (ext_jpg, _) =
            parse_wallpaper_data_url(&format!("data:image/jpg;base64,{sample}"))
                .expect("valid jpg data url");
        assert_eq!(ext_jpg, "jpg");

        let (ext_webp, _) =
            parse_wallpaper_data_url(&format!("data:image/webp;base64,{sample}"))
                .expect("valid webp data url");
        assert_eq!(ext_webp, "webp");

        let (ext_bmp, _) =
            parse_wallpaper_data_url(&format!("data:image/bmp;base64,{sample}"))
                .expect("valid bmp data url");
        assert_eq!(ext_bmp, "bmp");

        assert!(parse_wallpaper_data_url("https://example.com/wall.png").is_err());
        assert!(parse_wallpaper_data_url(&format!("data:image/svg+xml;base64,{sample}")).is_err());
        assert!(parse_wallpaper_data_url("data:image/png;base64,").is_err());
        assert!(parse_wallpaper_data_url("data:image/png;base64,!!!invalid!!!").is_err());

        assert_eq!(sanitize_wallpaper_stem("My Wallpaper_01.png"), "MyWallpaper_01");
        assert_eq!(
            sanitize_wallpaper_stem("C:\\Users\\demo\\Pictures\\neon-grid.jpeg"),
            "neon-grid"
        );
        assert_eq!(sanitize_wallpaper_stem("../../evil/path/wall.webp"), "wall");
        assert_eq!(sanitize_wallpaper_stem("..."), "custom");
        assert_eq!(sanitize_wallpaper_stem(""), "custom");
        assert_eq!(sanitize_wallpaper_stem(".png"), "custom");

        let long_name = format!("{}.png", "a".repeat(80));
        assert_eq!(sanitize_wallpaper_stem(&long_name).len(), 48);
    }

    #[cfg(windows)]
    #[test]
    fn probes_real_windows_wallpaper_and_autostart() {
        let wallpaper = get_windows_wallpaper().expect("get_windows_wallpaper");
        if wallpaper.exists {
            assert!(!wallpaper.path.trim().is_empty());
            if let Some(url) = &wallpaper.data_url {
                assert!(url.starts_with("data:image/"));
            }
        } else {
            assert!(wallpaper.data_url.is_none());
        }

        let autostart = get_windows_autostart().expect("get_windows_autostart");
        assert!(!autostart.executable_path.trim().is_empty());
        eprintln!(
            "[probe] wallpaper_exists={} path={} autostart_enabled={}",
            wallpaper.exists, wallpaper.path, autostart.enabled
        );
    }
