const _: () = ::protobuf::__internal::assert_compatible_gencode_version(
    "0.36.2-release",
);
pub(crate) static mut battle__BattleElement_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr = ::protobuf::__internal::runtime::MiniTableInitPtr(
    ::protobuf::__internal::runtime::MiniTablePtr::dangling(),
);
#[allow(non_camel_case_types)]
pub struct BattleElement {
    inner: ::protobuf::__internal::runtime::OwnedMessageInner<BattleElement>,
}
impl ::protobuf::Message for BattleElement {
    type MessageView<'msg> = BattleElementView<'msg>;
    type MessageMut<'msg> = BattleElementMut<'msg>;
}
impl ::std::default::Default for BattleElement {
    fn default() -> Self {
        Self::new()
    }
}
impl ::std::fmt::Debug for BattleElement {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
    }
}
unsafe impl ::std::marker::Sync for BattleElement {}
unsafe impl ::std::marker::Send for BattleElement {}
impl ::protobuf::Proxied for BattleElement {
    type View<'msg> = BattleElementView<'msg>;
}
impl ::protobuf::__internal::SealedInternal for BattleElement {}
impl ::protobuf::MutProxied for BattleElement {
    type Mut<'msg> = BattleElementMut<'msg>;
}
#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct BattleElementView<'msg> {
    inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, BattleElement>,
}
impl<'msg> ::protobuf::__internal::SealedInternal for BattleElementView<'msg> {}
impl<'msg> ::protobuf::MessageView<'msg> for BattleElementView<'msg> {
    type Message = BattleElement;
}
impl ::std::fmt::Debug for BattleElementView<'_> {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
    }
}
impl ::std::default::Default for BattleElementView<'_> {
    fn default() -> BattleElementView<'static> {
        ::protobuf::__internal::runtime::MessageViewInner::default().into()
    }
}
impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, BattleElement>>
for BattleElementView<'msg> {
    fn from(
        inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, BattleElement>,
    ) -> Self {
        Self { inner }
    }
}
#[allow(dead_code)]
impl<'msg> BattleElementView<'msg> {
    pub fn to_owned(&self) -> BattleElement {
        ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
    }
    pub fn x(self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(0, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn y(self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(1, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn z(self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(2, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn identity(self) -> u32 {
        unsafe {
            self.inner.ptr().get_u32_at_index(3, (0u32).into()).try_into().unwrap()
        }
    }
    pub fn b3sum(self) -> ::protobuf::View<'msg, ::protobuf::ProtoBytes> {
        let str_view = unsafe { self.inner.ptr().get_string_at_index(4, (b"").into()) };
        unsafe { str_view.as_ref() }
    }
}
unsafe impl ::std::marker::Sync for BattleElementView<'_> {}
unsafe impl ::std::marker::Send for BattleElementView<'_> {}
impl<'msg> ::protobuf::AsView for BattleElementView<'msg> {
    type Proxied = BattleElement;
    fn as_view(&self) -> ::protobuf::View<'msg, BattleElement> {
        *self
    }
}
impl<'msg> ::protobuf::IntoView<'msg> for BattleElementView<'msg> {
    fn into_view<'shorter>(self) -> BattleElementView<'shorter>
    where
        'msg: 'shorter,
    {
        self
    }
}
impl<'msg> ::protobuf::IntoProxied<BattleElement> for BattleElementView<'msg> {
    fn into_proxied(self, _private: ::protobuf::__internal::Private) -> BattleElement {
        let mut dst = BattleElement::new();
        assert!(
            unsafe { dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena()) }
        );
        dst
    }
}
impl<'msg> ::protobuf::IntoProxied<BattleElement> for BattleElementMut<'msg> {
    fn into_proxied(self, _private: ::protobuf::__internal::Private) -> BattleElement {
        ::protobuf::IntoProxied::into_proxied(
            ::protobuf::IntoView::into_view(self),
            _private,
        )
    }
}
impl ::protobuf::__internal::EntityType for BattleElement {
    type Tag = ::protobuf::__internal::entity_tag::MessageTag;
}
impl<'msg> ::protobuf::__internal::EntityType for BattleElementView<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::ViewProxyTag;
}
impl<'msg> ::protobuf::__internal::EntityType for BattleElementMut<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::MutProxyTag;
}
#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct BattleElementMut<'msg> {
    inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElement>,
}
impl<'msg> ::protobuf::__internal::SealedInternal for BattleElementMut<'msg> {}
impl<'msg> ::protobuf::MessageMut<'msg> for BattleElementMut<'msg> {
    type Message = BattleElement;
}
impl ::std::fmt::Debug for BattleElementMut<'_> {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
    }
}
impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElement>>
for BattleElementMut<'msg> {
    fn from(
        inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElement>,
    ) -> Self {
        Self { inner }
    }
}
#[allow(dead_code)]
impl<'msg> BattleElementMut<'msg> {
    #[doc(hidden)]
    pub fn as_message_mut_inner(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElement> {
        self.inner.reborrow()
    }
    pub fn to_owned(&self) -> BattleElement {
        ::protobuf::AsView::as_view(self).to_owned()
    }
    pub fn x(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(0, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_x(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(0, val.into()) }
    }
    pub fn y(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(1, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_y(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(1, val.into()) }
    }
    pub fn z(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(2, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_z(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(2, val.into()) }
    }
    pub fn identity(&self) -> u32 {
        unsafe {
            self.inner.ptr().get_u32_at_index(3, (0u32).into()).try_into().unwrap()
        }
    }
    pub fn set_identity(&mut self, val: u32) {
        unsafe { self.inner.ptr_mut().set_base_field_u32_at_index(3, val.into()) }
    }
    pub fn b3sum(&self) -> ::protobuf::View<'_, ::protobuf::ProtoBytes> {
        let str_view = unsafe { self.inner.ptr().get_string_at_index(4, (b"").into()) };
        unsafe { str_view.as_ref() }
    }
    pub fn set_b3sum(
        &mut self,
        val: impl ::protobuf::IntoProxied<::protobuf::ProtoBytes>,
    ) {
        unsafe {
            ::protobuf::__internal::runtime::message_set_bytes_field(
                ::protobuf::AsMut::as_mut(self).inner,
                4,
                val,
            );
        }
    }
}
unsafe impl ::std::marker::Send for BattleElementMut<'_> {}
unsafe impl ::std::marker::Sync for BattleElementMut<'_> {}
impl<'msg> ::protobuf::AsView for BattleElementMut<'msg> {
    type Proxied = BattleElement;
    fn as_view(&self) -> ::protobuf::View<'_, BattleElement> {
        self.inner.as_view().into()
    }
}
impl<'msg> ::protobuf::IntoView<'msg> for BattleElementMut<'msg> {
    fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, BattleElement>
    where
        'msg: 'shorter,
    {
        self.inner.as_view().into()
    }
}
impl<'msg> ::protobuf::AsMut for BattleElementMut<'msg> {
    type MutProxied = BattleElement;
    fn as_mut(&mut self) -> BattleElementMut<'msg> {
        self.inner.reborrow().into()
    }
}
impl<'msg> ::protobuf::IntoMut<'msg> for BattleElementMut<'msg> {
    fn into_mut<'shorter>(self) -> BattleElementMut<'shorter>
    where
        'msg: 'shorter,
    {
        self
    }
}
#[allow(dead_code)]
impl BattleElement {
    pub fn new() -> Self {
        Self {
            inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new(),
        }
    }
    #[doc(hidden)]
    pub fn as_message_mut_inner(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessageMutInner<'_, BattleElement> {
        ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
    }
    pub fn as_view(&self) -> BattleElementView<'_> {
        ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner)
            .into()
    }
    pub fn as_mut(&mut self) -> BattleElementMut<'_> {
        ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
            .into()
    }
    pub fn x(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(0, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_x(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(0, val.into()) }
    }
    pub fn y(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(1, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_y(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(1, val.into()) }
    }
    pub fn z(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(2, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_z(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(2, val.into()) }
    }
    pub fn identity(&self) -> u32 {
        unsafe {
            self.inner.ptr().get_u32_at_index(3, (0u32).into()).try_into().unwrap()
        }
    }
    pub fn set_identity(&mut self, val: u32) {
        unsafe { self.inner.ptr_mut().set_base_field_u32_at_index(3, val.into()) }
    }
    pub fn b3sum(&self) -> ::protobuf::View<'_, ::protobuf::ProtoBytes> {
        let str_view = unsafe { self.inner.ptr().get_string_at_index(4, (b"").into()) };
        unsafe { str_view.as_ref() }
    }
    pub fn set_b3sum(
        &mut self,
        val: impl ::protobuf::IntoProxied<::protobuf::ProtoBytes>,
    ) {
        unsafe {
            ::protobuf::__internal::runtime::message_set_bytes_field(
                ::protobuf::AsMut::as_mut(self).inner,
                4,
                val,
            );
        }
    }
}
impl ::std::ops::Drop for BattleElement {
    #[inline]
    fn drop(&mut self) {}
}
impl ::std::clone::Clone for BattleElement {
    fn clone(&self) -> Self {
        self.as_view().to_owned()
    }
}
impl ::protobuf::AsView for BattleElement {
    type Proxied = Self;
    fn as_view(&self) -> BattleElementView<'_> {
        self.as_view()
    }
}
impl ::protobuf::AsMut for BattleElement {
    type MutProxied = Self;
    fn as_mut(&mut self) -> BattleElementMut<'_> {
        self.as_mut()
    }
}
unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for BattleElement {
    fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
        static ONCE_LOCK: ::std::sync::OnceLock<
            ::protobuf::__internal::runtime::MiniTableInitPtr,
        > = ::std::sync::OnceLock::new();
        unsafe {
            ONCE_LOCK
                .get_or_init(|| {
                    super::battle_proto::battle__BattleElement_msg_init.0 = ::protobuf::__internal::runtime::build_mini_table(
                        "$!P!P!P)P0P",
                    );
                    ::protobuf::__internal::runtime::link_mini_table(
                        super::battle_proto::battle__BattleElement_msg_init.0,
                        &[],
                        &[],
                    );
                    ::protobuf::__internal::runtime::MiniTableInitPtr(
                        super::battle_proto::battle__BattleElement_msg_init.0,
                    )
                })
                .0
        }
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for BattleElement {
    fn get_arena(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> &::protobuf::__internal::runtime::Arena {
        self.inner.arena()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for BattleElement {
    type Msg = BattleElement;
    fn get_ptr_mut(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElement> {
        self.inner.ptr_mut()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for BattleElement {
    type Msg = BattleElement;
    fn get_ptr(
        &self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElement> {
        self.inner.ptr()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut
for BattleElementMut<'_> {
    type Msg = BattleElement;
    fn get_ptr_mut(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElement> {
        self.inner.ptr_mut()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for BattleElementMut<'_> {
    type Msg = BattleElement;
    fn get_ptr(
        &self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElement> {
        self.inner.ptr()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for BattleElementView<'_> {
    type Msg = BattleElement;
    fn get_ptr(
        &self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElement> {
        self.inner.ptr()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for BattleElementMut<'_> {
    fn get_arena(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> &::protobuf::__internal::runtime::Arena {
        self.inner.arena()
    }
}
pub(crate) static mut battle__BattleElementAck_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr = ::protobuf::__internal::runtime::MiniTableInitPtr(
    ::protobuf::__internal::runtime::MiniTablePtr::dangling(),
);
#[allow(non_camel_case_types)]
pub struct BattleElementAck {
    inner: ::protobuf::__internal::runtime::OwnedMessageInner<BattleElementAck>,
}
impl ::protobuf::Message for BattleElementAck {
    type MessageView<'msg> = BattleElementAckView<'msg>;
    type MessageMut<'msg> = BattleElementAckMut<'msg>;
}
impl ::std::default::Default for BattleElementAck {
    fn default() -> Self {
        Self::new()
    }
}
impl ::std::fmt::Debug for BattleElementAck {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
    }
}
unsafe impl ::std::marker::Sync for BattleElementAck {}
unsafe impl ::std::marker::Send for BattleElementAck {}
impl ::protobuf::Proxied for BattleElementAck {
    type View<'msg> = BattleElementAckView<'msg>;
}
impl ::protobuf::__internal::SealedInternal for BattleElementAck {}
impl ::protobuf::MutProxied for BattleElementAck {
    type Mut<'msg> = BattleElementAckMut<'msg>;
}
#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct BattleElementAckView<'msg> {
    inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, BattleElementAck>,
}
impl<'msg> ::protobuf::__internal::SealedInternal for BattleElementAckView<'msg> {}
impl<'msg> ::protobuf::MessageView<'msg> for BattleElementAckView<'msg> {
    type Message = BattleElementAck;
}
impl ::std::fmt::Debug for BattleElementAckView<'_> {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
    }
}
impl ::std::default::Default for BattleElementAckView<'_> {
    fn default() -> BattleElementAckView<'static> {
        ::protobuf::__internal::runtime::MessageViewInner::default().into()
    }
}
impl<
    'msg,
> From<::protobuf::__internal::runtime::MessageViewInner<'msg, BattleElementAck>>
for BattleElementAckView<'msg> {
    fn from(
        inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, BattleElementAck>,
    ) -> Self {
        Self { inner }
    }
}
#[allow(dead_code)]
impl<'msg> BattleElementAckView<'msg> {
    pub fn to_owned(&self) -> BattleElementAck {
        ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
    }
    pub fn x(self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(0, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn y(self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(1, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn z(self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(2, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn identity(self) -> u32 {
        unsafe {
            self.inner.ptr().get_u32_at_index(3, (0u32).into()).try_into().unwrap()
        }
    }
    pub fn b3sum(self) -> ::protobuf::View<'msg, ::protobuf::ProtoBytes> {
        let str_view = unsafe { self.inner.ptr().get_string_at_index(4, (b"").into()) };
        unsafe { str_view.as_ref() }
    }
}
unsafe impl ::std::marker::Sync for BattleElementAckView<'_> {}
unsafe impl ::std::marker::Send for BattleElementAckView<'_> {}
impl<'msg> ::protobuf::AsView for BattleElementAckView<'msg> {
    type Proxied = BattleElementAck;
    fn as_view(&self) -> ::protobuf::View<'msg, BattleElementAck> {
        *self
    }
}
impl<'msg> ::protobuf::IntoView<'msg> for BattleElementAckView<'msg> {
    fn into_view<'shorter>(self) -> BattleElementAckView<'shorter>
    where
        'msg: 'shorter,
    {
        self
    }
}
impl<'msg> ::protobuf::IntoProxied<BattleElementAck> for BattleElementAckView<'msg> {
    fn into_proxied(
        self,
        _private: ::protobuf::__internal::Private,
    ) -> BattleElementAck {
        let mut dst = BattleElementAck::new();
        assert!(
            unsafe { dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena()) }
        );
        dst
    }
}
impl<'msg> ::protobuf::IntoProxied<BattleElementAck> for BattleElementAckMut<'msg> {
    fn into_proxied(
        self,
        _private: ::protobuf::__internal::Private,
    ) -> BattleElementAck {
        ::protobuf::IntoProxied::into_proxied(
            ::protobuf::IntoView::into_view(self),
            _private,
        )
    }
}
impl ::protobuf::__internal::EntityType for BattleElementAck {
    type Tag = ::protobuf::__internal::entity_tag::MessageTag;
}
impl<'msg> ::protobuf::__internal::EntityType for BattleElementAckView<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::ViewProxyTag;
}
impl<'msg> ::protobuf::__internal::EntityType for BattleElementAckMut<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::MutProxyTag;
}
#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct BattleElementAckMut<'msg> {
    inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElementAck>,
}
impl<'msg> ::protobuf::__internal::SealedInternal for BattleElementAckMut<'msg> {}
impl<'msg> ::protobuf::MessageMut<'msg> for BattleElementAckMut<'msg> {
    type Message = BattleElementAck;
}
impl ::std::fmt::Debug for BattleElementAckMut<'_> {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
    }
}
impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElementAck>>
for BattleElementAckMut<'msg> {
    fn from(
        inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElementAck>,
    ) -> Self {
        Self { inner }
    }
}
#[allow(dead_code)]
impl<'msg> BattleElementAckMut<'msg> {
    #[doc(hidden)]
    pub fn as_message_mut_inner(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessageMutInner<'msg, BattleElementAck> {
        self.inner.reborrow()
    }
    pub fn to_owned(&self) -> BattleElementAck {
        ::protobuf::AsView::as_view(self).to_owned()
    }
    pub fn x(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(0, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_x(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(0, val.into()) }
    }
    pub fn y(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(1, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_y(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(1, val.into()) }
    }
    pub fn z(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(2, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_z(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(2, val.into()) }
    }
    pub fn identity(&self) -> u32 {
        unsafe {
            self.inner.ptr().get_u32_at_index(3, (0u32).into()).try_into().unwrap()
        }
    }
    pub fn set_identity(&mut self, val: u32) {
        unsafe { self.inner.ptr_mut().set_base_field_u32_at_index(3, val.into()) }
    }
    pub fn b3sum(&self) -> ::protobuf::View<'_, ::protobuf::ProtoBytes> {
        let str_view = unsafe { self.inner.ptr().get_string_at_index(4, (b"").into()) };
        unsafe { str_view.as_ref() }
    }
    pub fn set_b3sum(
        &mut self,
        val: impl ::protobuf::IntoProxied<::protobuf::ProtoBytes>,
    ) {
        unsafe {
            ::protobuf::__internal::runtime::message_set_bytes_field(
                ::protobuf::AsMut::as_mut(self).inner,
                4,
                val,
            );
        }
    }
}
unsafe impl ::std::marker::Send for BattleElementAckMut<'_> {}
unsafe impl ::std::marker::Sync for BattleElementAckMut<'_> {}
impl<'msg> ::protobuf::AsView for BattleElementAckMut<'msg> {
    type Proxied = BattleElementAck;
    fn as_view(&self) -> ::protobuf::View<'_, BattleElementAck> {
        self.inner.as_view().into()
    }
}
impl<'msg> ::protobuf::IntoView<'msg> for BattleElementAckMut<'msg> {
    fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, BattleElementAck>
    where
        'msg: 'shorter,
    {
        self.inner.as_view().into()
    }
}
impl<'msg> ::protobuf::AsMut for BattleElementAckMut<'msg> {
    type MutProxied = BattleElementAck;
    fn as_mut(&mut self) -> BattleElementAckMut<'msg> {
        self.inner.reborrow().into()
    }
}
impl<'msg> ::protobuf::IntoMut<'msg> for BattleElementAckMut<'msg> {
    fn into_mut<'shorter>(self) -> BattleElementAckMut<'shorter>
    where
        'msg: 'shorter,
    {
        self
    }
}
#[allow(dead_code)]
impl BattleElementAck {
    pub fn new() -> Self {
        Self {
            inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new(),
        }
    }
    #[doc(hidden)]
    pub fn as_message_mut_inner(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessageMutInner<'_, BattleElementAck> {
        ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
    }
    pub fn as_view(&self) -> BattleElementAckView<'_> {
        ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner)
            .into()
    }
    pub fn as_mut(&mut self) -> BattleElementAckMut<'_> {
        ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
            .into()
    }
    pub fn x(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(0, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_x(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(0, val.into()) }
    }
    pub fn y(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(1, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_y(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(1, val.into()) }
    }
    pub fn z(&self) -> f32 {
        unsafe {
            self.inner.ptr().get_f32_at_index(2, (0f32).into()).try_into().unwrap()
        }
    }
    pub fn set_z(&mut self, val: f32) {
        unsafe { self.inner.ptr_mut().set_base_field_f32_at_index(2, val.into()) }
    }
    pub fn identity(&self) -> u32 {
        unsafe {
            self.inner.ptr().get_u32_at_index(3, (0u32).into()).try_into().unwrap()
        }
    }
    pub fn set_identity(&mut self, val: u32) {
        unsafe { self.inner.ptr_mut().set_base_field_u32_at_index(3, val.into()) }
    }
    pub fn b3sum(&self) -> ::protobuf::View<'_, ::protobuf::ProtoBytes> {
        let str_view = unsafe { self.inner.ptr().get_string_at_index(4, (b"").into()) };
        unsafe { str_view.as_ref() }
    }
    pub fn set_b3sum(
        &mut self,
        val: impl ::protobuf::IntoProxied<::protobuf::ProtoBytes>,
    ) {
        unsafe {
            ::protobuf::__internal::runtime::message_set_bytes_field(
                ::protobuf::AsMut::as_mut(self).inner,
                4,
                val,
            );
        }
    }
}
impl ::std::ops::Drop for BattleElementAck {
    #[inline]
    fn drop(&mut self) {}
}
impl ::std::clone::Clone for BattleElementAck {
    fn clone(&self) -> Self {
        self.as_view().to_owned()
    }
}
impl ::protobuf::AsView for BattleElementAck {
    type Proxied = Self;
    fn as_view(&self) -> BattleElementAckView<'_> {
        self.as_view()
    }
}
impl ::protobuf::AsMut for BattleElementAck {
    type MutProxied = Self;
    fn as_mut(&mut self) -> BattleElementAckMut<'_> {
        self.as_mut()
    }
}
unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for BattleElementAck {
    fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
        static ONCE_LOCK: ::std::sync::OnceLock<
            ::protobuf::__internal::runtime::MiniTableInitPtr,
        > = ::std::sync::OnceLock::new();
        unsafe {
            ONCE_LOCK
                .get_or_init(|| {
                    super::battle_proto::battle__BattleElementAck_msg_init.0 = ::protobuf::__internal::runtime::build_mini_table(
                        "$!P!P!P)P0P",
                    );
                    ::protobuf::__internal::runtime::link_mini_table(
                        super::battle_proto::battle__BattleElementAck_msg_init.0,
                        &[],
                        &[],
                    );
                    ::protobuf::__internal::runtime::MiniTableInitPtr(
                        super::battle_proto::battle__BattleElementAck_msg_init.0,
                    )
                })
                .0
        }
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for BattleElementAck {
    fn get_arena(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> &::protobuf::__internal::runtime::Arena {
        self.inner.arena()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for BattleElementAck {
    type Msg = BattleElementAck;
    fn get_ptr_mut(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElementAck> {
        self.inner.ptr_mut()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for BattleElementAck {
    type Msg = BattleElementAck;
    fn get_ptr(
        &self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElementAck> {
        self.inner.ptr()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut
for BattleElementAckMut<'_> {
    type Msg = BattleElementAck;
    fn get_ptr_mut(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElementAck> {
        self.inner.ptr_mut()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr
for BattleElementAckMut<'_> {
    type Msg = BattleElementAck;
    fn get_ptr(
        &self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElementAck> {
        self.inner.ptr()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr
for BattleElementAckView<'_> {
    type Msg = BattleElementAck;
    fn get_ptr(
        &self,
        _private: ::protobuf::__internal::Private,
    ) -> ::protobuf::__internal::runtime::MessagePtr<BattleElementAck> {
        self.inner.ptr()
    }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for BattleElementAckMut<'_> {
    fn get_arena(
        &mut self,
        _private: ::protobuf::__internal::Private,
    ) -> &::protobuf::__internal::runtime::Arena {
        self.inner.arena()
    }
}
