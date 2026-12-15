use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const DEFAULT_COMMUNITY_ID: &str = "00000000-0000-0000-0000-000000000001";
pub const GENERAL_CHANNEL_ID: &str = "00000000-0000-0000-0000-000000000101";
pub const ANNOUNCEMENTS_CHANNEL_ID: &str = "00000000-0000-0000-0000-000000000102";
pub const DEV_CHANNEL_ID: &str = "00000000-0000-0000-0000-000000000103";
pub const LOUNGE_VOICE_ID: &str = "00000000-0000-0000-0000-000000000201";
pub const DEV_SYNC_VOICE_ID: &str = "00000000-0000-0000-0000-000000000202";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PresenceStatus {
    Online,
    Idle,
    Dnd,
    Invisible,
}

impl PresenceStatus {
    pub const ALL: [Self; 4] = [Self::Online, Self::Idle, Self::Dnd, Self::Invisible];

    pub fn from_api(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "idle" => Self::Idle,
            "dnd" | "busy" => Self::Dnd,
            "invisible" | "offline" => Self::Invisible,
            _ => Self::Online,
        }
    }

    pub fn api_str(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Idle => "idle",
            Self::Dnd => "dnd",
            Self::Invisible => "invisible",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Idle => "Idle",
            Self::Dnd => "Busy / Do Not Disturb",
            Self::Invisible => "Invisible",
        }
    }

    pub fn dot_color(self) -> u32 {
        match self {
            Self::Online => 0x3ba55c,
            Self::Idle => 0xf0b132,
            Self::Dnd => 0xef4444,
            Self::Invisible => 0x80848e,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ChannelKind {
    Text,
    Announcement,
    Voice,
}

impl ChannelKind {
    pub fn from_api(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "announcement" => Self::Announcement,
            "voice" => Self::Voice,
            _ => Self::Text,
        }
    }

    pub fn api_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Announcement => "announcement",
            Self::Voice => "voice",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Announcement => "Announcement",
            Self::Voice => "Voice",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Role {
    pub id: String,
    pub community_id: String,
    pub name: String,
    pub color: u32,
    pub position: i32,
    pub administrator: bool,
    pub manage_channels: bool,
    pub moderate_members: bool,
    pub send_messages: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CommunityMember {
    pub user_id: String,
    pub display_name: String,
    pub username: String,
    pub presence: PresenceStatus,
    pub role_ids: Vec<String>,
    pub timed_out_until: u64,
    pub banned: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Community {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon_color: u32,
    pub banner_color: u32,
    pub owner_id: String,
    pub verification_level: String,
    pub blocked_words: String,
    pub block_links: bool,
    pub invite_code: String,
    pub joined: bool,
    pub roles: Vec<Role>,
    pub members: Vec<CommunityMember>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub community_id: String,
    pub name: String,
    pub category: String,
    pub kind: ChannelKind,
    pub topic: String,
    pub slow_mode_secs: u32,
    pub is_private: bool,
    pub is_nsfw: bool,
    pub position: i32,
    pub unread_count: u32,
    pub mention_count: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    pub count: u32,
    #[serde(default)]
    pub me: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PollOption {
    pub label: String,
    pub votes: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Poll {
    pub question: String,
    pub options: Vec<PollOption>,
    pub voted_option: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AttachmentItem {
    pub id: String,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: usize,
    pub url: String,
    #[serde(default)]
    pub local_path: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThreadReply {
    pub id: String,
    pub author: String,
    pub author_handle: String,
    pub time: String,
    pub body: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RichMessage {
    pub id: String,
    pub channel_id: String,
    pub community_id: String,
    pub author: String,
    pub author_handle: String,
    pub time: String,
    pub body: String,
    pub reply_to_id: Option<String>,
    pub reply_preview: Option<String>,
    pub pinned: bool,
    pub saved: bool,
    pub edited_at: String,
    pub attachments: Vec<AttachmentItem>,
    pub reactions: Vec<Reaction>,
    pub poll: Option<Poll>,
    pub thread_replies: Vec<ThreadReply>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: String,
    pub community_id: String,
    pub actor: String,
    pub action: String,
    pub target: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModReport {
    pub id: String,
    pub community_id: String,
    pub target: String,
    pub reason: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Friend {
    pub id: String,
    pub email: String,
    pub name: String,
    pub handle: String,
    pub status: String, // "accepted" | "pending" | "blocked"
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DmMessage {
    pub id: String,
    pub author_name: String,
    pub author_handle: String,
    pub time: String,
    pub body: String,
    pub attachments: Vec<AttachmentItem>,
    pub read_by: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DmThread {
    pub id: String,
    pub title: String,
    pub is_group: bool,
    pub members: Vec<String>,
    pub unread_count: u32,
    pub messages: Vec<DmMessage>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub time: String,
    pub read: bool,
    pub channel_id: Option<String>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct VoiceParticipant {
    pub name: String,
    pub handle: String,
    pub is_self: bool,
    pub muted: bool,
    pub deafened: bool,
    pub camera_on: bool,
    pub screenshare_on: bool,
    pub speaking: bool,
    pub volume_pct: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommunitySettingsTab {
    Overview,
    Roles,
    Members,
    Moderation,
    Invites,
    AuditLog,
    Reports,
}

impl CommunitySettingsTab {
    pub const ALL: [Self; 7] = [
        Self::Overview,
        Self::Roles,
        Self::Members,
        Self::Moderation,
        Self::Invites,
        Self::AuditLog,
        Self::Reports,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Roles => "Roles",
            Self::Members => "Members",
            Self::Moderation => "AutoMod",
            Self::Invites => "Invites",
            Self::AuditLog => "Audit Log",
            Self::Reports => "Reports",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ServerTemplate {
    Custom,
    Gaming,
    Engineering,
    Study,
    Friends,
}

impl ServerTemplate {
    pub const ALL: [Self; 5] = [
        Self::Custom,
        Self::Gaming,
        Self::Engineering,
        Self::Study,
        Self::Friends,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Custom => "Create My Own",
            Self::Gaming => "Gaming Squad",
            Self::Engineering => "Engineering Team",
            Self::Study => "Study Group",
            Self::Friends => "Local Community",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Custom => "Start fresh with just #general and get building.",
            Self::Gaming => "LFG, clip-share, party voice, and tournament talk.",
            Self::Engineering => "Standups, code review, incidents, and design critique.",
            Self::Study => "Focus rooms, resources, exam prep, and accountability.",
            Self::Friends => "A cozy hangout with lounge voice and daily chat.",
        }
    }

    pub fn accent(self) -> u32 {
        match self {
            Self::Custom => 0x8b5cf6,
            Self::Gaming => 0xf59e0b,
            Self::Engineering => 0x38bdf8,
            Self::Study => 0x3fd8a2,
            Self::Friends => 0xf472b6,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RightPanelMode {
    MemberList,
    ProfileSummary,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum WorkspaceModal {
    None,
    CreateOrJoinCommunity,
    CommunitySettings(CommunitySettingsTab),
    CreateChannel,
    EditChannel(String),
    CreatePoll,
    ThreadView(String),
    InboxDrawer,
    PinnedAndSaved,
    PresencePicker,
    ReportModal(String),
    MemberProfile(String),
    ShortcutsHelp,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FriendsFilter {
    All,
    Pending,
    AddFriend,
    Blocked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalWorkspaceCache {
    pub communities: Vec<Community>,
    pub channels: Vec<Channel>,
    pub messages: Vec<RichMessage>,
    pub audit_logs: Vec<AuditEntry>,
    pub reports: Vec<ModReport>,
    pub friends: Vec<Friend>,
    pub dm_threads: Vec<DmThread>,
    pub notifications: Vec<NotificationItem>,
    pub muted_communities: HashSet<String>,
    pub muted_channels: HashSet<String>,
    #[serde(default)]
    pub collapsed_categories: HashSet<String>,
    #[serde(default)]
    pub nsfw_acknowledged: HashSet<String>,
    pub last_community_id: String,
    pub last_channel_id: String,
}

impl Default for LocalWorkspaceCache {
    fn default() -> Self {
        let default_roles = vec![
            Role {
                id: "role-admin".into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "Founder".into(),
                color: 0xfacc15,
                position: 0,
                administrator: true,
                manage_channels: true,
                moderate_members: true,
                send_messages: true,
            },
            Role {
                id: "role-mod".into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "Moderator".into(),
                color: 0x38bdf8,
                position: 1,
                administrator: false,
                manage_channels: true,
                moderate_members: true,
                send_messages: true,
            },
            Role {
                id: "role-member".into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "Member".into(),
                color: 0xa855f7,
                position: 2,
                administrator: false,
                manage_channels: false,
                moderate_members: false,
                send_messages: true,
            },
        ];

        let default_members = vec![
            CommunityMember {
                user_id: "00000000-0000-0000-0000-000000000001".into(),
                display_name: "Victus Core".into(),
                username: "victus".into(),
                presence: PresenceStatus::Online,
                role_ids: vec!["role-admin".into()],
                timed_out_until: 0,
                banned: false,
            },
            CommunityMember {
                user_id: "member-sophie".into(),
                display_name: "Sophie Fortune".into(),
                username: "sophiefortune".into(),
                presence: PresenceStatus::Idle,
                role_ids: vec!["role-mod".into()],
                timed_out_until: 0,
                banned: false,
            },
        ];

        let communities = vec![
            Community {
                id: DEFAULT_COMMUNITY_ID.into(),
                name: "Vicinity".into(),
                description: "Official Victus Cloud space — No Shop. No Orbs. No Nitro. Just community.".into(),
                icon_color: 0x6366f1,
                banner_color: 0x9b4dff,
                owner_id: "local-owner".into(),
                verification_level: "low".into(),
                blocked_words: "spam,scam".into(),
                block_links: false,
                invite_code: "VIC-VICTUS".into(),
                joined: true,
                roles: default_roles,
                members: default_members,
            },
            Community {
                id: "00000000-0000-0000-0000-000000000002".into(),
                name: "Victus Builders".into(),
                description: "Design systems, GPUI shaders, Rust async infrastructure, and release builds.".into(),
                icon_color: 0xf59e0b,
                banner_color: 0xd946ef,
                owner_id: "local-owner".into(),
                verification_level: "medium".into(),
                blocked_words: String::new(),
                block_links: false,
                invite_code: "VIC-BUILD1".into(),
                joined: true,
                roles: vec![],
                members: vec![],
            },
        ];

        let channels = vec![
            Channel {
                id: GENERAL_CHANNEL_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "general".into(),
                category: "TEXT CHANNELS".into(),
                kind: ChannelKind::Text,
                topic: "Everyday community chat and Victus Cloud updates".into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position: 0,
                unread_count: 0,
                mention_count: 0,
            },
            Channel {
                id: ANNOUNCEMENTS_CHANNEL_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "announcements".into(),
                category: "TEXT CHANNELS".into(),
                kind: ChannelKind::Announcement,
                topic: "Release notes, milestones, and platform news".into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position: 1,
                unread_count: 1,
                mention_count: 1,
            },
            Channel {
                id: DEV_CHANNEL_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "development".into(),
                category: "TEXT CHANNELS".into(),
                kind: ChannelKind::Text,
                topic: "Engineering discussions, Rust, GPUI, and tooling".into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position: 2,
                unread_count: 0,
                mention_count: 0,
            },
            Channel {
                id: LOUNGE_VOICE_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "Lounge".into(),
                category: "VOICE CHANNELS".into(),
                kind: ChannelKind::Voice,
                topic: "Casual community voice & screen-share room".into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position: 3,
                unread_count: 0,
                mention_count: 0,
            },
            Channel {
                id: DEV_SYNC_VOICE_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                name: "Dev Sync".into(),
                category: "VOICE CHANNELS".into(),
                kind: ChannelKind::Voice,
                topic: "Engineering standup & live pair programming".into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position: 4,
                unread_count: 0,
                mention_count: 0,
            },
            Channel {
                id: "00000000-0000-0000-0000-000000000301".into(),
                community_id: "00000000-0000-0000-0000-000000000002".into(),
                name: "design-critique".into(),
                category: "DESIGN & RUST".into(),
                kind: ChannelKind::Text,
                topic: "Figma pixels, GPUI canvas curves, and motion polish".into(),
                slow_mode_secs: 0,
                is_private: false,
                is_nsfw: false,
                position: 0,
                unread_count: 2,
                mention_count: 0,
            },
        ];

        let messages = vec![
            RichMessage {
                id: "msg-welcome-1".into(),
                channel_id: GENERAL_CHANNEL_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                author: "Victus Core".into(),
                author_handle: "@victus".into(),
                time: "Today".into(),
                body: "Welcome to **Vicinity**! Use **+ Attach** to share images or files, **Create Poll** to vote with your community, or click any message to **Reply**, **Thread**, **React**, or **Pin**.".into(),
                reply_to_id: None,
                reply_preview: None,
                pinned: true,
                saved: false,
                edited_at: String::new(),
                attachments: vec![],
                reactions: vec![
                    Reaction {
                        emoji: "💜".into(),
                        count: 4,
                        me: false,
                    },
                    Reaction {
                        emoji: "🚀".into(),
                        count: 3,
                        me: false,
                    },
                ],
                poll: None,
                thread_replies: vec![],
            },
            RichMessage {
                id: "msg-announce-1".into(),
                channel_id: ANNOUNCEMENTS_CHANNEL_ID.into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                author: "Victus Core".into(),
                author_handle: "@victus".into(),
                time: "Release".into(),
                body: "Vicinity Desktop now includes Communities, Roles & AutoMod, Threads, Polls, File Uploads, DMs, Friends, Global Search (`from:`, `in:`, `has:attachment`), and Voice Room controls.".into(),
                reply_to_id: None,
                reply_preview: None,
                pinned: true,
                saved: true,
                edited_at: String::new(),
                attachments: vec![],
                reactions: vec![Reaction {
                    emoji: "🔥".into(),
                    count: 5,
                    me: true,
                }],
                poll: Some(Poll {
                    question: "Which space feature should we expand next?".into(),
                    options: vec![
                        PollOption {
                            label: "Voice video grid & WebRTC TURN relay".into(),
                            votes: 7,
                        },
                        PollOption {
                            label: "Custom community sticker packs".into(),
                            votes: 4,
                        },
                        PollOption {
                            label: "Keyboard-first command palette".into(),
                            votes: 3,
                        },
                    ],
                    voted_option: None,
                }),
                thread_replies: vec![],
            },
        ];

        let friends = vec![
            Friend {
                id: "fr-sophie".into(),
                email: "sophie@victuscloud.com".into(),
                name: "Sophie Fortune".into(),
                handle: "@sophiefortune".into(),
                status: "accepted".into(),
            },
            Friend {
                id: "fr-alex".into(),
                email: "alex@victuscloud.com".into(),
                name: "Alex Rowan".into(),
                handle: "@alexrowan".into(),
                status: "pending".into(),
            },
        ];

        let dm_threads = vec![DmThread {
            id: "dm-sophie".into(),
            title: "Sophie Fortune".into(),
            is_group: false,
            members: vec!["@sophiefortune".into()],
            unread_count: 1,
            messages: vec![DmMessage {
                id: "dmm-1".into(),
                author_name: "Sophie Fortune".into(),
                author_handle: "@sophiefortune".into(),
                time: "Earlier".into(),
                body: "Hey! The dark-violet Vicinity shell looks sharp. Let me know when you want to test Voice Room screen sharing.".into(),
                attachments: vec![],
                read_by: vec!["@sophiefortune".into()],
            }],
        }];

        let notifications = vec![
            NotificationItem {
                id: "notif-1".into(),
                kind: "mention".into(),
                title: "Welcome to Vicinity".into(),
                body: "@victus pinned release highlights in #announcements".into(),
                time: "Just now".into(),
                read: false,
                channel_id: Some(ANNOUNCEMENTS_CHANNEL_ID.into()),
            },
            NotificationItem {
                id: "notif-2".into(),
                kind: "dm".into(),
                title: "Direct message from Sophie Fortune".into(),
                body: "Hey! The dark-violet Vicinity shell looks sharp.".into(),
                time: "Earlier".into(),
                read: false,
                channel_id: None,
            },
        ];

        Self {
            communities,
            channels,
            messages,
            audit_logs: vec![AuditEntry {
                id: "audit-1".into(),
                community_id: DEFAULT_COMMUNITY_ID.into(),
                actor: "victus".into(),
                action: "community.bootstrap".into(),
                target: "Vicinity".into(),
                created_at: "Initialized".into(),
            }],
            reports: vec![],
            friends,
            dm_threads,
            notifications,
            muted_communities: HashSet::new(),
            muted_channels: HashSet::new(),
            collapsed_categories: HashSet::new(),
            nsfw_acknowledged: HashSet::new(),
            last_community_id: DEFAULT_COMMUNITY_ID.into(),
            last_channel_id: GENERAL_CHANNEL_ID.into(),
        }
    }
}
