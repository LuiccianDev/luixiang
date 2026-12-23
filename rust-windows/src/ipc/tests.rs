    use super::*;

    #[test]
    fn parses_netsh_firewall_rule_english_and_spanish_private_only() {
        let en = "Rule Name:                            Luixiang Android Bridge (LAN Privada TLS)\nEnabled:                              Yes\nDirection:                            In\nProfiles:                             Private\nAction:                               Allow\n";
        assert_eq!(parse_netsh_firewall_rule_output(en, true), (true, true));

        let es = "Nombre de regla:                      Luixiang Android Bridge (LAN Privada TLS)\nHabilitada:                           Sí\nDirección:                            Entrada\nPerfiles:                             Privado\nAcción:                               Permitir\n";
        assert_eq!(parse_netsh_firewall_rule_output(es, true), (true, true));

        let unsafe_pub = "Rule Name:                            Luixiang Android Bridge (LAN Privada TLS)\nProfiles:                             Private,Public\n";
        assert_eq!(parse_netsh_firewall_rule_output(unsafe_pub, true), (true, false));

        assert_eq!(
            parse_netsh_firewall_rule_output("No rules match the specified criteria.", true),
            (false, false)
        );
        assert_eq!(parse_netsh_firewall_rule_output("", false), (false, false));

        let cmd = format_bridge_firewall_command_preview(8765);
        assert!(cmd.contains("-Profile Private"));
        assert!(cmd.contains("-LocalPort 8765"));
    }

    #[test]
    fn firewall_command_preview_fallback_uses_luixiang_notch_and_canonical_rule_name() {
        assert_eq!(
            BRIDGE_FIREWALL_RULE_NAME,
            "Luixiang Android Bridge (LAN Privada TLS)"
        );
        let fallback_cmd = format_bridge_firewall_command_preview_with_exe(8765, None);
        assert!(fallback_cmd.contains(
            "-DisplayName \"Luixiang Android Bridge (LAN Privada TLS)\""
        ));
        assert!(fallback_cmd.contains(
            "-Program (Join-Path $env:LOCALAPPDATA 'Programs\\Luixiang Notch\\luixiang.exe')"
        ));
        let injected = format_bridge_firewall_command_preview_with_exe(
            8765,
            Some(r"C:\Temp\app$(Write-Host X)'s\luixiang.exe"),
        );
        assert!(injected.contains("-Program 'C:\\Temp\\app$(Write-Host X)''s\\luixiang.exe'"));
        assert!(!fallback_cmd.contains("helpers\\"));
        assert!(fallback_cmd.contains("-Protocol TCP -LocalPort 8765 -Profile Private -Action Allow"));
    }

    #[test]
    fn hit_regions_payload_deserializes_with_and_without_top_rects() {
        let legacy = serde_json::json!({
            "rects": [{ "x": 860.0, "y": 0.0, "width": 144.0, "height": 30.0 }],
            "fullCapture": false
        });
        let parsed_legacy: HitRegionsPayload = serde_json::from_value(legacy).unwrap();
        assert!(parsed_legacy.top_rects.is_none());
        assert_eq!(parsed_legacy.rects.len(), 1);

        let split = serde_json::json!({
            "rects": [
                { "x": 860.0, "y": 0.0, "width": 144.0, "height": 30.0 },
                { "x": 1890.0, "y": 400.0, "width": 30.0, "height": 120.0 }
            ],
            "topRects": [
                { "x": 860.0, "y": 0.0, "width": 144.0, "height": 30.0 }
            ],
            "fullCapture": false
        });
        let parsed_split: HitRegionsPayload = serde_json::from_value(split).unwrap();
        assert_eq!(parsed_split.top_rects.as_ref().unwrap().len(), 1);
        assert_eq!(parsed_split.rects.len(), 2);
    }

    #[tokio::test]
    async fn run_blocking_ipc_executes_off_calling_thread_and_preserves_envelope() {
        let caller_tid = std::thread::current().id();
        let res = run_blocking_ipc(move || {
            let worker_tid = std::thread::current().id();
            assert_ne!(caller_tid, worker_tid);
            IpcEnvelope::ok(true)
        })
        .await
        .expect("async IPC result");
        assert!(res.ok);
        assert_eq!(res.data, Some(true));
    }

    #[test]
    fn settings_window_url_sanitizes_tabs_and_encodes_prewarm_hidden_flag() {
        assert_eq!(
            build_settings_window_url(None, false, false),
            "index.html?window=settings&hidden=1"
        );
        assert_eq!(
            build_settings_window_url(Some("dictation"), true, true),
            "index.html?window=settings&tab=dictation&calibrate=1"
        );
        assert_eq!(
            build_settings_window_url(Some("top/../../evil?x=1"), false, true),
            "index.html?window=settings&tab=topevilx1"
        );
    }

    #[test]
    fn require_windows_hello_helper_is_fail_closed_on_poisoned_mutex() {
        let mut cfg = AppPersistedSettings::default();
        cfg.vault_policy.require_windows_hello = false;
        let settings = Arc::new(Mutex::new(cfg));
        assert!(!read_require_windows_hello(&settings));

        let poisoned = Arc::clone(&settings);
        let _ = std::thread::spawn(move || {
            let _guard = poisoned.lock().unwrap();
            panic!("intentional poison for fail-closed test");
        })
        .join();

        assert!(
            read_require_windows_hello(&settings),
            "Poisoned settings mutex must fail closed to require_windows_hello = true"
        );
    }

    #[test]
    fn patch_settings_requires_windows_hello_when_disabling_vault_protection() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-hello-gate-{}",
            crate::storage::unix_timestamp_ms()
        ));
        let paths = StoragePaths::in_directory(&dir);
        let settings = Mutex::new(AppPersistedSettings::default());
        let policy_lock = Mutex::new(());
        let lease = HelloUnlockLease::new();
        assert!(settings.lock().unwrap().vault_policy.require_windows_hello);

        let disable_patch = serde_json::json!({
            "vaultPolicy": { "requireWindowsHello": false }
        });

        // 1. Cancelled / failed Windows Hello blocks downgrading require_windows_hello
        let rejected = apply_settings_patch_with_hello_gate(
            &settings,
            &policy_lock,
            &lease,
            &paths,
            disable_patch.clone(),
            |_| Err(VaultError::hello_cancelled("User cancelled Windows Hello")),
        );
        assert!(!rejected.ok);
        assert_eq!(
            rejected.error.as_ref().map(|e| e.code.as_str()),
            Some("VAULT_HELLO_CANCELLED")
        );
        assert!(
            settings.lock().unwrap().vault_policy.require_windows_hello,
            "Failed Windows Hello must keep require_windows_hello = true"
        );

        // 2. Verified Windows Hello allows downgrading require_windows_hello
        let allowed = apply_settings_patch_with_hello_gate(
            &settings,
            &policy_lock,
            &lease,
            &paths,
            disable_patch,
            |_| {
                Ok(HelloVerifyData {
                    verified: true,
                    message: "Verified".to_string(),
                })
            },
        );
        assert!(allowed.ok);
        assert!(!settings.lock().unwrap().vault_policy.require_windows_hello);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_target_validator_allows_http_https_and_rejects_dangerous_schemes() {
        assert_eq!(
            classify_and_validate_open_target("https://example.com/docs?q=1"),
            Ok(ValidatedOpenTarget::HttpUrl(
                "https://example.com/docs?q=1".to_string()
            ))
        );
        assert_eq!(
            classify_and_validate_open_target("http://localhost:3000/status"),
            Ok(ValidatedOpenTarget::HttpUrl(
                "http://localhost:3000/status".to_string()
            ))
        );

        for blocked in [
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "ms-msdt:/id PCWDiagnostic",
            "shell:AppsFolder",
            "search-ms:query=test",
            "cmd:whoami",
            "https://example.com/has space",
            "",
        ] {
            assert!(
                classify_and_validate_open_target(blocked).is_err(),
                "Expected target `{blocked}` to be rejected"
            );
        }
    }

    #[test]
    fn open_target_validator_rejects_unc_and_device_paths() {
        for blocked in [
            r"\\attacker\share\payload.txt",
            r"//attacker/share/payload.txt",
            r"\/attacker\share",
            r"/\attacker/share",
            r"\\.\PhysicalDrive0",
            r"\\?\C:\Windows\win.ini",
            r"\\?\UNC\server\share\file.txt",
        ] {
            assert!(
                classify_and_validate_open_target(blocked).is_err(),
                "Expected UNC/device path `{blocked}` to be rejected"
            );
        }
    }

    #[test]
    fn open_target_validator_canonicalizes_local_file_and_strips_verbatim_prefix() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-open-target-test-{}",
            crate::storage::unix_timestamp_ms()
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let file = dir.join("sample.txt");
        std::fs::write(&file, "hello").expect("write temp file");

        let validated_file =
            classify_and_validate_open_target(file.to_str().unwrap()).expect("valid local file");
        match validated_file {
            ValidatedOpenTarget::LocalFile(p) => {
                let s = p.to_string_lossy();
                assert!(
                    !s.starts_with(r"\\?\"),
                    "Canonical path must strip Win32 verbatim prefix for Explorer: {s}"
                );
                assert!(p.exists());
            }
            other => panic!("Expected LocalFile, got {other:?}"),
        }

        let validated_dir =
            classify_and_validate_open_target(dir.to_str().unwrap()).expect("valid local dir");
        assert!(matches!(validated_dir, ValidatedOpenTarget::LocalDir(_)));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tray_localization_strings_switch_between_en_and_es_cleanly() {
        let en = tray_localization_strings(Some("en"));
        assert_eq!(en.toggle_notch, "Expand / Collapse Notch");
        assert_eq!(en.display_menu, "Display");
        assert_eq!(en.display_primary, "Primary");
        assert_eq!(en.open_settings, "Luixiang Settings");
        assert_eq!(en.quit, "Quit Luixiang");
        assert_eq!(
            format_tray_monitor_label("DELL U2723QE", "3840x2160", true, en),
            "DELL U2723QE (3840x2160 · Primary)"
        );

        let es = tray_localization_strings(Some("es-PE"));
        assert_eq!(es.toggle_notch, "Expandir / Contraer Notch");
        assert_eq!(es.display_menu, "Pantalla");
        assert_eq!(es.display_primary, "Principal");
        assert_eq!(es.open_settings, "Configuración de Luixiang");
        assert_eq!(es.quit, "Salir de Luixiang");
        assert_eq!(
            format_tray_monitor_label("DELL U2723QE", "3840x2160", true, es),
            "DELL U2723QE (3840x2160 · Principal)"
        );
        assert_eq!(
            format_tray_monitor_label("HDMI-2", "1920x1080", false, es),
            "HDMI-2 (1920x1080)"
        );
    }
