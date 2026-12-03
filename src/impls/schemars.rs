use {
    crate::SmallVec,
    alloc::borrow::Cow,
    core::alloc::Allocator,
    schemars::{
        JsonSchema,
        Schema,
        SchemaGenerator
    }
};

#[cfg_attr(docsrs, doc(cfg(feature = "schemars")))]
impl<Item: JsonSchema, const INLINE: usize, Heap: Allocator> JsonSchema
    for SmallVec<Item, INLINE, Heap>
{
    fn inline_schema() -> bool { <alloc::vec::Vec<Item> as JsonSchema>::inline_schema() }

    fn schema_name() -> Cow<'static, str> { <alloc::vec::Vec<Item> as JsonSchema>::schema_name() }

    fn schema_id() -> Cow<'static, str> { <alloc::vec::Vec<Item> as JsonSchema>::schema_id() }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        <alloc::vec::Vec<Item> as JsonSchema>::json_schema(generator)
    }
}
