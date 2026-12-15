#[path = "battle.u.pb.rs"]
#[allow(nonstandard_style, unused)]
pub mod battle_proto;
#[allow(nonstandard_style, unused)]
#[doc(inline)]
pub use battle_proto::*;
#[allow(nonstandard_style, unused)]
pub mod __unstable {
    pub static BATTLE_DESCRIPTOR_INFO: ::protobuf::__internal::runtime::__unstable::DescriptorInfo = ::protobuf::__internal::runtime::__unstable::DescriptorInfo {
        descriptor: b"\n\x0c\x62\x61ttle.proto\x12\x06\x62\x61ttle\"Q\n\rBattleElement\x12\t\n\x01x\x18\x01 \x01(\x02\x12\t\n\x01y\x18\x02 \x01(\x02\x12\t\n\x01z\x18\x03 \x01(\x02\x12\x10\n\x08identity\x18\x04 \x01(\r\x12\r\n\x05\x62\x33sum\x18\x05 \x01(\x0c\"T\n\x10\x42\x61ttleElementAck\x12\t\n\x01x\x18\x01 \x01(\x02\x12\t\n\x01y\x18\x02 \x01(\x02\x12\t\n\x01z\x18\x03 \x01(\x02\x12\x10\n\x08identity\x18\x04 \x01(\r\x12\r\n\x05\x62\x33sum\x18\x05 \x01(\x0c\x32U\n\x0c\x42\x61ttleStream\x12\x45\n\x0eStreamElements\x12\x15.battle.BattleElement\x1a\x18.battle.BattleElementAck(\x01\x30\x01\x62\x06proto3",
        deps: &[],
    };
}
