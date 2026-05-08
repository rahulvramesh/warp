use serde::{Deserialize, Serialize};
use warp_core::ui::appearance::Appearance;

use crate::{
    cloud_object::{
        model::{
            generic_string_model::{GenericStringModel, GenericStringObjectId, StringModel},
            json_model::{JsonModel, JsonSerializer},
        },
        GenericCloudObject, GenericStringObjectFormat, GenericStringObjectUniqueKey,
        JsonObjectType, Revision, ServerCloudObject,
    },
    drive::{
        items::{ssh_host::WarpDriveSshHost, WarpDriveItem},
        CloudObjectTypeAndId,
    },
    server::{ids::SyncId, sync_queue::QueueItem},
};

pub type CloudSshHost = GenericCloudObject<GenericStringObjectId, CloudSshHostModel>;
pub type CloudSshHostModel = GenericStringModel<SshHostProfile, JsonSerializer>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshHostProfile {
    pub display_name: String,
    pub hostname: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<SshIdentityRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<SshProxyMetadata>,
}

impl Default for SshHostProfile {
    fn default() -> Self {
        Self {
            display_name: String::new(),
            hostname: String::new(),
            port: default_ssh_port(),
            username: String::new(),
            identity: None,
            proxy: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshIdentityRef {
    pub reference: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshProxyMetadata {
    pub hostname: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

const fn default_ssh_port() -> u16 {
    22
}

impl SshHostProfile {
    pub fn connection_label(&self) -> String {
        if self.username.is_empty() {
            format!("{}:{}", self.hostname, self.port)
        } else {
            format!("{}@{}:{}", self.username, self.hostname, self.port)
        }
    }
}

impl StringModel for SshHostProfile {
    type CloudObjectType = CloudSshHost;

    fn model_type_name(&self) -> &'static str {
        "SSH host"
    }

    fn should_enforce_revisions() -> bool {
        true
    }

    fn model_format() -> GenericStringObjectFormat {
        GenericStringObjectFormat::Json(Self::json_object_type())
    }

    fn should_show_activity_toasts() -> bool {
        true
    }

    fn warn_if_unsaved_at_quit() -> bool {
        true
    }

    fn display_name(&self) -> String {
        if self.display_name.is_empty() {
            self.connection_label()
        } else {
            self.display_name.clone()
        }
    }

    fn set_display_name(&mut self, name: &str) {
        self.display_name = name.to_owned();
    }

    fn renders_in_warp_drive(&self) -> bool {
        true
    }

    fn supports_linking(&self) -> bool {
        true
    }

    fn update_object_queue_item(
        &self,
        revision_ts: Option<Revision>,
        object: &Self::CloudObjectType,
    ) -> QueueItem {
        QueueItem::UpdateSshHost {
            model: object.model().clone().into(),
            id: object.id,
            revision: revision_ts.or_else(|| object.metadata.revision.clone()),
        }
    }

    fn new_from_server_update(&self, server_cloud_object: &ServerCloudObject) -> Option<Self> {
        if let ServerCloudObject::SshHost(server_ssh_host) = server_cloud_object {
            return Some(server_ssh_host.model.clone().string_model);
        }
        None
    }

    fn uniqueness_key(&self) -> Option<GenericStringObjectUniqueKey> {
        None
    }

    fn to_warp_drive_item(
        &self,
        id: SyncId,
        _appearance: &Appearance,
        ssh_host: &CloudSshHost,
    ) -> Option<Box<dyn WarpDriveItem>> {
        Some(Box::new(WarpDriveSshHost::new(
            CloudObjectTypeAndId::GenericStringObject {
                object_type: GenericStringObjectFormat::Json(JsonObjectType::SshHost),
                id,
            },
            ssh_host.clone(),
        )))
    }
}

impl JsonModel for SshHostProfile {
    fn json_object_type() -> JsonObjectType {
        JsonObjectType::SshHost
    }
}
