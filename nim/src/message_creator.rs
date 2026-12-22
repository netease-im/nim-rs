use crate::*;

// Release the bridge allocation even if copying a nested field unwinds.
struct Created<T> {
    value: *mut T,
    release: unsafe extern "C" fn(*mut T),
}

impl<T> Drop for Created<T> {
    fn drop(&mut self) {
        unsafe { (self.release)(self.value) }
    }
}

impl Message {
    fn create(invoke: impl FnOnce(*mut *mut sys::Message) -> sys::Error) -> Result<Self> {
        with_service(|| {
            let mut result = Created {
                value: std::ptr::null_mut(),
                release: sys::nim_message_creator_release_message,
            };
            check(invoke(&mut result.value))?;
            let message = unsafe { result.value.as_ref() }
                .ok_or_else(|| Error::new(ErrorCode::Internal, "missing created message"))?;
            Ok(unsafe { Self::from_raw(message) })
        })
    }

    /// 创建文本消息。
    /// - `text` 消息正文。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::text("hello")
    /// }
    /// ```
    pub fn text(text: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_text_message(text.into(), result)
        })
    }

    /// 创建图片消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    /// - `width` 宽度，单位像素。
    /// - `height` 高度，单位像素。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::image("photo.png", "", "", 640, 480)
    /// }
    /// ```
    pub fn image(
        path: &str,
        name: &str,
        scene_name: &str,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_image_message(
                path.into(),
                name.into(),
                scene_name.into(),
                width,
                height,
                result,
            )
        })
    }

    /// 创建语音消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    /// - `duration` 播放时长，单位毫秒。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::audio("voice.aac", "", "", 1200)
    /// }
    /// ```
    pub fn audio(path: &str, name: &str, scene_name: &str, duration: u32) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_audio_message(
                path.into(),
                name.into(),
                scene_name.into(),
                duration,
                result,
            )
        })
    }

    /// 创建视频消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    /// - `duration` 播放时长，单位毫秒。
    /// - `width` 宽度，单位像素。
    /// - `height` 高度，单位像素。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::video("clip.mp4", "", "", 5000, 640, 480)
    /// }
    /// ```
    pub fn video(
        path: &str,
        name: &str,
        scene_name: &str,
        duration: u32,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_video_message(
                path.into(),
                name.into(),
                scene_name.into(),
                duration,
                width,
                height,
                result,
            )
        })
    }

    /// 创建文件消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::file("report.pdf", "", "")
    /// }
    /// ```
    pub fn file(path: &str, name: &str, scene_name: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_file_message(
                path.into(),
                name.into(),
                scene_name.into(),
                result,
            )
        })
    }

    /// 创建位置消息。
    /// - `latitude` 纬度，单位度。
    /// - `longitude` 经度，单位度。
    /// - `address` 地址描述。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::location(30.25, 120.15, "West Lake")
    /// }
    /// ```
    pub fn location(latitude: f64, longitude: f64, address: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_location_message(
                latitude,
                longitude,
                address.into(),
                result,
            )
        })
    }

    /// 创建自定义消息，附件为 [`MessageAttachment::Universal`]。
    /// - `text` 消息正文。
    /// - `raw_attachment` 业务编码的附件报文。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::custom("sticker", "wave")
    /// }
    /// ```
    pub fn custom(text: &str, raw_attachment: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_custom_message(
                text.into(),
                raw_attachment.into(),
                result,
            )
        })
    }

    /// 创建带子类型的自定义消息，附件为 [`MessageAttachment::Custom`]。
    /// - `raw_attachment` 业务编码的附件报文。
    /// - `sub_type` 消息子类型，负值按 0 处理。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::custom_with_attachment("wave", 42)
    /// }
    /// ```
    pub fn custom_with_attachment(raw_attachment: &str, sub_type: i32) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_custom_message_with_attachment(
                raw_attachment.into(),
                sub_type,
                result,
            )
        })
    }

    /// 创建提示消息。
    /// - `text` 消息正文。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::tips("Meeting started")
    /// }
    /// ```
    pub fn tips(text: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_message_creator_create_tips_message(text.into(), result)
        })
    }

    /// 创建转发消息。
    /// - `message` 原消息。文件类附件须与消息类型匹配且已有 URL，转发副本会清空本地路径。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。原消息类型不支持转发，或图片、音频、视频、文件消息
    /// 缺少附件、附件类型不匹配或 URL 为空时，返回 191004。
    /// 发送时仍会校验附件。例如，`attachment` 为 `None` 的位置消息可以创建转发副本，但发送时会失败。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     let source = Message::text("hello")?;
    ///     Message::forward(&source)
    /// }
    /// ```
    pub fn forward(message: &Message) -> Result<Self> {
        Self::create(|result| unsafe {
            let inputs = Inputs::default();
            sys::nim_message_creator_create_forward_message(&message.to_raw(&inputs), result)
        })
    }

    /// 创建话单消息。
    /// - `call_type` 业务定义的通话类型。
    /// - `channel_id` 通话频道 ID。
    /// - `status` 业务定义的通话状态。
    /// - `durations` 各成员通话时长，单位秒。
    /// - `text` 消息正文。
    ///
    /// [`Client::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Message;
    /// fn example() -> nim::Result<Message> {
    ///     Message::call(1, "meeting", 2, &[], "Call ended")
    /// }
    /// ```
    pub fn call(
        call_type: i32,
        channel_id: &str,
        status: i32,
        durations: &[MessageCallDuration],
        text: &str,
    ) -> Result<Self> {
        Self::create(|result| unsafe {
            let inputs = Inputs::default();
            let durations = sys::MessageCallDurationList {
                data: inputs.list(durations.iter().map(|item| item.to_raw(&inputs)).collect()),
                len: durations.len(),
            };
            sys::nim_message_creator_create_call_message(
                call_type,
                channel_id.into(),
                status,
                durations,
                text.into(),
                result,
            )
        })
    }
}

impl ChatroomMessage {
    fn create(invoke: impl FnOnce(*mut *mut sys::ChatroomMessage) -> sys::Error) -> Result<Self> {
        let _guard = chatroom_client::initialized()?;
        let mut result = Created {
            value: std::ptr::null_mut(),
            release: sys::nim_chatroom_message_creator_release_message,
        };
        check(invoke(&mut result.value))?;
        let message = unsafe { result.value.as_ref() }
            .ok_or_else(|| Error::new(ErrorCode::Internal, "missing created message"))?;
        Ok(unsafe { Self::from_raw(message) })
    }

    /// 创建聊天室文本消息。
    /// - `text` 消息正文。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::text("hello")
    /// }
    /// ```
    pub fn text(text: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_text_message(text.into(), result)
        })
    }

    /// 创建聊天室图片消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    /// - `width` 宽度，单位像素。
    /// - `height` 高度，单位像素。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::image("photo.png", "", "", 640, 480)
    /// }
    /// ```
    pub fn image(
        path: &str,
        name: &str,
        scene_name: &str,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_image_message(
                path.into(),
                name.into(),
                scene_name.into(),
                width,
                height,
                result,
            )
        })
    }

    /// 创建聊天室语音消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    /// - `duration` 播放时长，单位毫秒。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::audio("voice.aac", "", "", 1200)
    /// }
    /// ```
    pub fn audio(path: &str, name: &str, scene_name: &str, duration: u32) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_audio_message(
                path.into(),
                name.into(),
                scene_name.into(),
                duration,
                result,
            )
        })
    }

    /// 创建聊天室视频消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    /// - `duration` 播放时长，单位毫秒。
    /// - `width` 宽度，单位像素。
    /// - `height` 高度，单位像素。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::video("clip.mp4", "", "", 5000, 640, 480)
    /// }
    /// ```
    pub fn video(
        path: &str,
        name: &str,
        scene_name: &str,
        duration: u32,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_video_message(
                path.into(),
                name.into(),
                scene_name.into(),
                duration,
                width,
                height,
                result,
            )
        })
    }

    /// 创建聊天室文件消息。
    /// - `path` 本地文件路径，SDK 会同步读取文件信息。
    /// - `name` 显示名称，留空时取文件名。
    /// - `scene_name` 存储场景，留空时使用默认 IM 场景。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::file("report.pdf", "", "")
    /// }
    /// ```
    pub fn file(path: &str, name: &str, scene_name: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_file_message(
                path.into(),
                name.into(),
                scene_name.into(),
                result,
            )
        })
    }

    /// 创建聊天室位置消息。
    /// - `latitude` 纬度，单位度。
    /// - `longitude` 经度，单位度。
    /// - `address` 地址描述。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::location(30.25, 120.15, "West Lake")
    /// }
    /// ```
    pub fn location(latitude: f64, longitude: f64, address: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_location_message(
                latitude,
                longitude,
                address.into(),
                result,
            )
        })
    }

    /// 创建聊天室自定义消息，附件为 [`MessageAttachment::Universal`]。
    /// - `raw_attachment` 业务编码的附件报文。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::custom("wave")
    /// }
    /// ```
    pub fn custom(raw_attachment: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_custom_message(raw_attachment.into(), result)
        })
    }

    /// 创建聊天室带子类型的自定义消息，附件为 [`MessageAttachment::Custom`]。
    /// - `raw_attachment` 业务编码的附件报文。
    /// - `sub_type` 消息子类型，负值按 0 处理。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::custom_with_attachment("wave", 42)
    /// }
    /// ```
    pub fn custom_with_attachment(raw_attachment: &str, sub_type: i32) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_custom_message_with_attachment(
                raw_attachment.into(),
                sub_type,
                result,
            )
        })
    }

    /// 创建聊天室提示消息。
    /// - `text` 消息正文。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     ChatroomMessage::tips("Meeting started")
    /// }
    /// ```
    pub fn tips(text: &str) -> Result<Self> {
        Self::create(|result| unsafe {
            sys::nim_chatroom_message_creator_create_tips_message(text.into(), result)
        })
    }

    /// 创建聊天室转发消息。
    /// - `message` 原消息。文件类附件须与消息类型匹配且已有 URL，转发副本会清空本地路径。
    ///
    /// [`ChatroomClient::init`] 后同步调用，返回带新客户端 ID 和创建时间的消息。
    /// 未初始化返回 191001。原消息类型不支持转发，或图片、音频、视频、文件消息
    /// 缺少附件、附件类型不匹配或 URL 为空时，返回 191004。
    /// 发送时仍会校验附件。例如，`attachment` 为 `None` 的位置消息可以创建转发副本，但发送时会失败。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomMessage;
    /// fn example() -> nim::Result<ChatroomMessage> {
    ///     let source = ChatroomMessage::text("hello")?;
    ///     ChatroomMessage::forward(&source)
    /// }
    /// ```
    pub fn forward(message: &ChatroomMessage) -> Result<Self> {
        Self::create(|result| unsafe {
            let inputs = Inputs::default();
            sys::nim_chatroom_message_creator_create_forward_message(
                &message.to_raw(&inputs),
                result,
            )
        })
    }
}
