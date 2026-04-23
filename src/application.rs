/* application.rs
 *
 * Copyright 2026 Ondřej Doněk
 *
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * SPDX-License-Identifier: MPL-2.0
 */

use gettextrs::gettext;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::config::PKGDATADIR;
use crate::config::VERSION;
use crate::FootbalDataViewerWindow;

fn db_path() -> String {
    if PKGDATADIR.is_empty() {
        "./data/chanceliga.sqlite".to_string()
    } else {
        format!("{PKGDATADIR}/chanceliga.sqlite")
    }
}

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct FootbalDataViewerApplication {}

    #[glib::object_subclass]
    impl ObjectSubclass for FootbalDataViewerApplication {
        const NAME: &'static str = "FootbalDataViewerApplication";
        type Type = super::FootbalDataViewerApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for FootbalDataViewerApplication {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_gactions();
            obj.set_accels_for_action("app.quit", &["<primary>q"]);
        }
    }

    impl ApplicationImpl for FootbalDataViewerApplication {
        // We connect to the activate callback to create a window when the application
        // has been launched. Additionally, this callback notifies us when the user
        // tries to launch a "second instance" of the application. When they try
        // to do that, we'll just present any existing window.
        fn activate(&self) {
            let application = self.obj();
            // Get the current window or create one if necessary
            let window = application.active_window().unwrap_or_else(|| {
                let window = FootbalDataViewerWindow::new(&*application);
                window.upcast()
            });

            // Ask the window manager/compositor to present the window
            window.present();
        }
    }

    impl GtkApplicationImpl for FootbalDataViewerApplication {}
    impl AdwApplicationImpl for FootbalDataViewerApplication {}
}

glib::wrapper! {
    pub struct FootbalDataViewerApplication(ObjectSubclass<imp::FootbalDataViewerApplication>)
        @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl FootbalDataViewerApplication {
    pub fn new(application_id: &str, flags: &gio::ApplicationFlags) -> Self {
        glib::Object::builder()
            .property("application-id", application_id)
            .property("flags", flags)
            .property("resource-base-path", "/io/github/ondrejd/FootbalDataViewer")
            .build()
    }

    fn setup_gactions(&self) {
        let quit_action = gio::ActionEntry::builder("quit")
            .activate(move |app: &Self, _, _| app.quit())
            .build();
        let about_action = gio::ActionEntry::builder("about")
            .activate(move |app: &Self, _, _| app.show_about())
            .build();
        self.add_action_entries([quit_action, about_action]);
    }

    fn show_about(&self) {
        let window = self.active_window().unwrap();
        let about = adw::AboutDialog::builder()
            .application_name("footbal-data-viewer")
            .application_icon("io.github.ondrejd.FootbalDataViewer")
            .developer_name("Ondřej Doněk")
            .version(VERSION)
            .developers(vec!["Ondřej Doněk"])
            // Translators: Replace "translator-credits" with your name/username, and optionally an email or URL.
            .translator_credits(&gettext("translator-credits"))
            .copyright("© 2026 Ondřej Doněk")
            .build();

        about.present(Some(&window));
    }
}
