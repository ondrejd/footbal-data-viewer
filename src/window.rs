/* window.rs
 *
 * Copyright 2026 Ondřej Doněk
 *
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * SPDX-License-Identifier: MPL-2.0
 */

use gtk::prelude::*;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/io/github/ondrejd/FootbalDataViewer/window.ui")]
    pub struct FootbalDataViewerWindow {
        #[template_child]
        pub sidebar: TemplateChild<adw::Sidebar>,
        #[template_child]
        pub fixtures_action: TemplateChild<adw::SidebarItem>,
        #[template_child]
        pub teams_action: TemplateChild<adw::SidebarItem>,
        #[template_child]
        pub players_action: TemplateChild<adw::SidebarItem>,
        #[template_child]
        pub statistics_action: TemplateChild<adw::SidebarItem>,
        #[template_child]
        pub content_stack: TemplateChild<adw::ViewStack>,
        #[template_child]
        pub split_view: TemplateChild<adw::NavigationSplitView>,
        #[template_child]
        pub fixtures_nav_view: TemplateChild<adw::NavigationView>,
        #[template_child]
        pub teams_nav_view: TemplateChild<adw::NavigationView>,
        #[template_child]
        pub players_nav_view: TemplateChild<adw::NavigationView>,
        #[template_child]
        pub statistics_placeholder: TemplateChild<gtk::Label>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for FootbalDataViewerWindow {
        const NAME: &'static str = "FootbalDataViewerWindow";
        type Type = super::FootbalDataViewerWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for FootbalDataViewerWindow {
        fn constructed(&self) {
            self.parent_constructed();

            let stack = self.content_stack.get();
            let teams = self.teams_nav_view.get();
            stack.set_visible_child(&teams);
        }
    }

    #[gtk::template_callbacks]
    impl FootbalDataViewerWindow {
        #[template_callback]
        fn sidebar_activated_cb(&self, index: u32) {
            let stack = self.content_stack.get();
            let split_view = self.split_view.get();
            let sidebar = self.sidebar.get();

            if let Some(item) = sidebar.item(index) {
                if item == self.fixtures_action.get() {
                    stack.set_visible_child(&self.fixtures_nav_view.get());
                } else if item == self.teams_action.get() {
                    stack.set_visible_child(&self.teams_nav_view.get());
                } else if item == self.players_action.get() {
                    stack.set_visible_child(&self.players_nav_view.get());
                } else if item == self.statistics_action.get() {
                    stack.set_visible_child(&self.statistics_placeholder.get());
                }
            }

            split_view.set_show_content(true);
        }
    }
    impl WidgetImpl for FootbalDataViewerWindow {}
    impl WindowImpl for FootbalDataViewerWindow {}
    impl ApplicationWindowImpl for FootbalDataViewerWindow {}
    impl AdwApplicationWindowImpl for FootbalDataViewerWindow {}
}

glib::wrapper! {
    pub struct FootbalDataViewerWindow(ObjectSubclass<imp::FootbalDataViewerWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl FootbalDataViewerWindow {
    pub fn new<P: IsA<gtk::Application>>(application: &P) -> Self {
        glib::Object::builder()
            .property("application", application)
            .build()
    }
}
