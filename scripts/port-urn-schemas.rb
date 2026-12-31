# frozen_string_literal: true

# (Re)generates crates/pubid-core/src/pubid_urn/schemas.rs from the ruby
# declarations (lib/pubid/<flavor>/pubid_urn_schema.rb) — the Rust mirror
# of pubid-ts/scripts/port-urn-schemas.rb. For every flavor schema the
# FlavorSchema is serialized: the flavor-level atoms/facets (the common
# prefix every type carries, in declaration order) and one TypeSpec per
# concrete type with its positional core and any extra atoms/facets.
#
#   ruby scripts/port-urn-schemas.rb <pubid-checkout> [schemas.rs]

require "json"

PUBID_REF = ARGV[0] or
  raise "usage: ruby scripts/port-urn-schemas.rb <pubid-checkout> [schemas.rs]"
OUT = ARGV[1] ? File.expand_path(ARGV[1]) : File.expand_path("../crates/pubid-core/src/pubid_urn/schemas.rs", __dir__)

$LOAD_PATH.unshift File.expand_path("lib", PUBID_REF)
require "pubid"

found = {}
Pubid::PubidUrn.singleton_class.prepend(Module.new do
  define_method(:define) do |flavor, &block|
    schema = super(flavor, &block)
    found[flavor] = schema
    schema
  end
end)

SCHEMA_FILES = Dir.glob(File.join(PUBID_REF, "lib", "pubid", "*", "pubid_urn_schema.rb")).sort
raise "no pubid_urn_schema.rb under #{PUBID_REF}/lib/pubid" if SCHEMA_FILES.empty?

SCHEMA_FILES.each { |file| load file }

def q(value)
  JSON.generate(value.to_s)
end

def struct_entry(name, fields, indent)
  pad = " " * indent
  body = fields.map { |key, value| "#{pad}    #{key}: #{value},\n" }.join
  "#{name} {\n#{body}#{pad}}"
end

def core_entry(path, kind, indent = 12)
  struct_entry("CoreSpec", [["path", q(path)], ["kind", q(kind)]], indent)
end

def slot_entry(path, name, kind, indent = 12)
  struct_entry("SlotSpec", [["path", q(path)], ["name", q(name)], ["kind", q(kind)]], indent)
end

# Rustfmt expands every struct literal past the small-heuristic width, and
# lays a one-element array out inline (`&[SlotSpec {\n … \n        }]`)
# while a longer one puts each element on its own line.
def array_of(entries)
  return "&[]" if entries.empty?

  if entries.size == 1
    "&[#{yield(entries.first, 8)}]"
  else
    body = entries.map { |entry| "            #{yield(entry, 12)},\n" }.join
    "&[\n#{body}        ]"
  end
end

def slot_array(entries)
  array_of(entries) { |(path, name, kind), indent| slot_entry(path, name, kind, indent) }
end

def core_array(entries)
  array_of(entries) { |(path, kind), indent| core_entry(path, kind, indent) }
end

def common_prefix(lists)
  first = lists.first || []
  shared = first.each_index.take_while { |i| lists.all? { |list| list[i] == first[i] } }
  first[0...shared.size]
end

def object_key(obj)
  [obj.path, obj.respond_to?(:prefix) ? obj.prefix : obj.name, obj.kind]
end

HEADER = <<~RUST
  //! GENERATED FILE — do not edit. Regenerate with
  //! `ruby scripts/port-urn-schemas.rb <pubid-checkout>` from the ruby
  //! `lib/pubid/<flavor>/pubid_urn_schema.rb` declarations (the same source
  //! the pubid-ts schema tables are generated from).
  //!
  //! The pubid-scheme URN schema tables of every flavor: each flavor's
  //! flavor-level atoms and facets, and each concrete type's positional core
  //! plus the atoms/facets it adds after the flavor-level ones.

  /// One positional core slot: the dotted path into the identifier hash and
  /// the value kind (`string` or `int`).
  #[derive(Debug, Clone, Copy)]
  pub struct CoreSpec {
      pub path: &'static str,
      pub kind: &'static str,
  }

  /// One prefixed atom (or facet) slot: the dotted path, the URN prefix
  /// (a facet's name), and the value kind.
  #[derive(Debug, Clone, Copy)]
  pub struct SlotSpec {
      pub path: &'static str,
      pub name: &'static str,
      pub kind: &'static str,
  }

  /// One flavor's schema: the flavor-level atoms (in canonical order) and
  /// facets that every type of the flavor carries.
  #[derive(Debug, Clone, Copy)]
  pub struct FlavorSpec {
      pub flavor: &'static str,
      pub atoms: &'static [SlotSpec],
      pub facets: &'static [SlotSpec],
  }

  /// The URN shape of one concrete identifier type: its positional core and
  /// the atoms/facets it adds after its flavor's.
  #[derive(Debug, Clone, Copy)]
  pub struct TypeSpec {
      pub type_tag: &'static str,
      pub flavor: &'static str,
      pub token: &'static str,
      pub core: &'static [CoreSpec],
      pub atoms: &'static [SlotSpec],
      pub facets: &'static [SlotSpec],
  }

  /// Every flavor's schema, ordered by flavor.
  pub static FLAVORS: &[FlavorSpec] = &[
RUST

lines = [HEADER.chomp]
flavors = found.keys.sort
flavor_tables = {}
flavors.each do |flavor|
  schema = found[flavor]
  types = schema.types.values
  raise "#{flavor}: no types declared" if types.empty?

  flavor_atoms = common_prefix(types.map(&:atoms))
  flavor_facets = common_prefix(types.map(&:facets))
  flavor_tables[flavor] = [flavor_atoms, flavor_facets]

  lines << "    FlavorSpec {"
  lines << "        flavor: #{q(flavor)},"
  lines << "        atoms: #{slot_array(flavor_atoms.map { |a| object_key(a) })},"
  lines << "        facets: #{slot_array(flavor_facets.map { |f| object_key(f) })},"
  lines << "    },"
end
lines << "];"
lines << ""
lines << "/// Every concrete type of every flavor, ordered by flavor and type tag."
lines << "pub static TYPES: &[TypeSpec] = &["
count = 0
flavors.each do |flavor|
  schema = found[flavor]
  flavor_atoms, flavor_facets = flavor_tables[flavor]
  schema.types.values.sort_by(&:type).each do |type|
    core = type.core.zip(type.core_kinds).map { |path, kind| [path.join("."), kind] }
    atoms = type.atoms.drop(flavor_atoms.size).map { |a| object_key(a) }
    facets = type.facets.drop(flavor_facets.size).map { |f| object_key(f) }
    lines << "    TypeSpec {"
    lines << "        type_tag: #{q(type.type)},"
    lines << "        flavor: #{q(type.flavor)},"
    lines << "        token: #{q(type.token)},"
    lines << "        core: #{core_array(core)},"
    lines << "        atoms: #{slot_array(atoms)},"
    lines << "        facets: #{slot_array(facets)},"
    lines << "    },"
    count += 1
  end
end
lines << "];"
File.write(OUT, lines.join("\n") + "\n")
warn "regenerated #{OUT}: #{flavors.size} flavors, #{count} types"
