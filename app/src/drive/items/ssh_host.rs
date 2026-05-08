use warpui::{
    elements::{Container, Flex, MouseStateHandle, ParentElement},
    fonts::Weight,
    ui_components::components::{UiComponent, UiComponentStyles},
    AppContext, Element,
};

use crate::{
    appearance::Appearance,
    cloud_object::{
        model::{generic_string_model::StringModel, ssh_host::CloudSshHost},
        CloudObjectMetadata,
    },
    drive::{index::DriveIndexAction, CloudObjectTypeAndId, DriveObjectType},
    themes::theme::Fill,
};

use super::{WarpDriveItem, WarpDriveItemId};

#[derive(Clone)]
pub struct WarpDriveSshHost {
    id: CloudObjectTypeAndId,
    ssh_host: CloudSshHost,
}

impl WarpDriveSshHost {
    pub fn new(id: CloudObjectTypeAndId, ssh_host: CloudSshHost) -> Self {
        Self { id, ssh_host }
    }
}

impl WarpDriveItem for WarpDriveSshHost {
    fn display_name(&self) -> Option<String> {
        Some(self.ssh_host.model().string_model.display_name())
    }

    fn metadata(&self) -> Option<&CloudObjectMetadata> {
        Some(&self.ssh_host.metadata)
    }

    fn object_type(&self) -> Option<DriveObjectType> {
        Some(DriveObjectType::SshHost)
    }

    fn secondary_icon(&self, _color: Option<Fill>) -> Option<Box<dyn Element>> {
        None
    }

    fn click_action(&self) -> Option<DriveIndexAction> {
        Some(DriveIndexAction::OpenObject(self.id))
    }

    fn preview(&self, appearance: &Appearance) -> Option<Box<dyn Element>> {
        let profile = &self.ssh_host.model().string_model;
        let title = appearance
            .ui_builder()
            .wrappable_text(profile.display_name(), true)
            .with_style(UiComponentStyles {
                font_color: Some(
                    appearance
                        .theme()
                        .main_text_color(appearance.theme().background())
                        .into(),
                ),
                font_size: Some(14.),
                font_weight: Some(Weight::Bold),
                ..Default::default()
            })
            .build()
            .finish();

        let connection = appearance
            .ui_builder()
            .label(profile.connection_label())
            .with_style(UiComponentStyles {
                font_family_id: Some(appearance.ui_font_family()),
                font_color: Some(
                    appearance
                        .theme()
                        .sub_text_color(appearance.theme().surface_2())
                        .into(),
                ),
                font_size: Some(12.),
                ..Default::default()
            })
            .build()
            .finish();

        Some(
            Flex::column()
                .with_child(Container::new(title).finish())
                .with_child(Container::new(connection).with_margin_top(4.).finish())
                .finish(),
        )
    }

    fn warp_drive_id(&self) -> WarpDriveItemId {
        WarpDriveItemId::Object(self.id)
    }

    fn sync_status_icon(
        &self,
        sync_queue_is_dequeueing: bool,
        hover_state: MouseStateHandle,
        appearance: &Appearance,
    ) -> Option<Box<dyn Element>> {
        self.ssh_host.metadata.pending_changes_statuses.render_icon(
            sync_queue_is_dequeueing,
            hover_state,
            appearance,
        )
    }

    fn action_summary(&self, _app: &AppContext) -> Option<String> {
        None
    }

    fn clone_box(&self) -> Box<dyn WarpDriveItem> {
        Box::new(self.clone())
    }
}
