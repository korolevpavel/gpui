#[cfg(test)]
mod chooser_probe {
    use super::*;
    use ashpd::zbus;
    type Options = gpui_util::collections::FxHashMap<String, zbus::OwnedVariant>;
    struct Chooser;

    async fn respond(connection: &zbus::Connection, header: zbus::message::Header<'_>, options: Options, uris: Vec<&str>) -> zbus::fdo::Result<zbus::OwnedObjectPath> {
        let sender = header.sender().unwrap();
        let token: &str = options["handle_token"].downcast_ref().unwrap();
        let path = format!("/org/freedesktop/portal/desktop/request/{}/{token}", sender.trim_start_matches(':').replace('.', "_"));
        let path = zbus::OwnedObjectPath::try_from(path).unwrap();
        let mut results = gpui_util::collections::FxHashMap::<&str, zbus::Variant>::default();
        results.insert("uris", zbus::Variant::from(uris));
        connection.emit_signal(Some(sender), &path, "org.freedesktop.portal.Request", "Response", &(0_u32, results)).await?;
        Ok(path)
    }

    #[zbus::interface(name = "org.freedesktop.portal.FileChooser", crate = "ashpd::zbus")]
    impl Chooser {
        #[zbus(property, name = "version")]
        fn version(&self) -> u32 { 4 }

        async fn open_file(&self, #[zbus(connection)] connection: &zbus::Connection, #[zbus(header)] header: zbus::message::Header<'_>, _parent_window: String, _title: String, options: Options) -> zbus::fdo::Result<zbus::OwnedObjectPath> {
            respond(connection, header, options, vec!["file:///tmp/a%20b", "trash:///tmp/wrong", "file:///tmp/suffix%00", "file:///tmp/z"]).await
        }

        async fn save_file(&self, #[zbus(connection)] connection: &zbus::Connection, #[zbus(header)] header: zbus::message::Header<'_>, _parent_window: String, _title: String, options: Options) -> zbus::fdo::Result<zbus::OwnedObjectPath> {
            respond(connection, header, options, vec!["trash:///tmp/wrong"]).await
        }
    }

    fn run(open: bool) {
        let platform = Rc::new(LinuxPlatform::new(WindowingModes::HEADLESS));
        platform.set_initial_windowing(WindowingRequest::Headless);
        let app = platform.clone();
        let success = Rc::new(std::cell::Cell::new(false));
        let check = success.clone();
        platform.run(Box::new(move || {
            let executor = app.foreground_executor();
            executor.spawn(async move {
                let _portal = zbus::connection::Builder::session().serve_at("/org/freedesktop/portal/desktop", Chooser).unwrap().name("org.freedesktop.portal.Desktop").unwrap().build().await.unwrap();
                if open {
                    let result = app.prompt_for_paths(PathPromptOptions { files:true, directories:false, multiple:true, prompt:None }).await.unwrap().unwrap().unwrap();
                    println!("chosen: {result:?}");
                    check.set(result == vec![PathBuf::from("/tmp/a b"), PathBuf::from("/tmp/z")]);
                } else {
                    let result = app.prompt_for_new_path(Path::new("/tmp"), Some("a.jpg")).await.unwrap().unwrap();
                    println!("chosen: {result:?}");
                    check.set(result.is_none());
                }
                app.quit();
            }).detach();
        }));
        assert!(success.get());
    }

    #[test]
    fn chooser_open() { run(true); }

    #[test]
    fn chooser_save() { run(false); }
}
