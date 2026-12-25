//! # FileSystem::DTO::Type::Bits::Test: checked bitmask tests

mod UnknownMatchesOnlyZero;

mod IndividualFlags;

mod LinksAreAdmissible;

mod BothBaseBitsAreNotAdmissible;

mod UnknownBitsAreNotAdmissible;

mod KnownValuesMapToTheEnum;

mod SerdeIsNumeric;

mod EnumRoundTrips;
