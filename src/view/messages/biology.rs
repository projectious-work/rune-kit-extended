//! `BiologyMessages`: the texts of the notations of biology.

use super::set::message_set;

message_set! {
    /// The texts of the feature `biology`, in English by default. A host replaces them with
    /// `Kit::with_ext`.
    BiologyMessages {
        /// The name of the search field of an alignment.
        find_motif: "Find a motif",
        /// The name of the search field of a tree of descent.
        find_name: "Find a name",
        /// Where the search is; knows `{place}` and `{count}`.
        found: "{place} of {count}",
        /// What the search says without a match.
        found_nothing: "Not found",
        /// The name of the menu for the colors; knows `{by}`.
        shading: "Color: {by}",
        /// Colors by what is the same in most sequences.
        by_identity: "Same residue",
        /// Colors by what is the same or similar.
        by_similarity: "Similar residue",
        /// Colors by the class of a residue.
        by_chemistry: "Residue type",
        /// No colors.
        by_nothing: "None",
        /// The switch of the sequence logo.
        logo: "Logo",
        /// The switch of the row with the most frequent residues.
        consensus_row: "Consensus",
        /// The name of that row.
        consensus: "Consensus",
        /// The name of the logo beside it; knows `{most}`, the height of it.
        logo_scale: "Logo, 0 to {most} bits",
        /// What an alignment is; knows `{count}` and `{width}`.
        alignment_summary: "{count} sequences, {width} columns",
        /// A residue of an alignment; knows `{name}`, `{residue}`, `{number}` and `{column}`.
        alignment_residue: "{name}: {residue} {number}, column {column}",
        /// A gap of an alignment; knows `{name}` and `{column}`.
        alignment_gap: "{name}: gap, column {column}",
        /// Added to both; knows `{residue}` and `{percent}`.
        alignment_most: "{residue} in {percent} % of the sequences",
        /// A line of a sequence for assistive technology; knows `{name}`, `{from}`, `{to}` and
        /// `{residues}`.
        alignment_line: "{name}, columns {from} to {to}: {residues}",
        /// A class of residues.
        class_hydrophobic: "Hydrophobic",
        /// A class of residues.
        class_aromatic: "Aromatic",
        /// A class of residues.
        class_basic: "Basic (+)",
        /// A class of residues.
        class_acidic: "Acidic (−)",
        /// A class of residues.
        class_polar: "Polar",
        /// A class of residues.
        class_special: "Cysteine, glycine, proline",
        /// A base.
        class_adenine: "Adenine",
        /// A base.
        class_cytosine: "Cytosine",
        /// A base.
        class_guanine: "Guanine",
        /// Two bases, of which one is in DNA and one in RNA.
        class_thymine: "Thymine or uracil",
        /// The switch between the chain and the wheel of a helix.
        wheel: "Helical wheel",
        /// The side above the membrane.
        outside: "Outside",
        /// The side below the membrane.
        inside: "Inside",
        /// A stretch in the membrane; knows `{number}`.
        helix: "Helix {number}",
        /// What a protein is; knows `{count}` and `{helices}`.
        membrane_summary: "Residues: {count}, helices in the membrane: {helices}",
        /// A residue of a protein; knows `{residue}`, `{number}` and `{place}`.
        membrane_residue: "{residue} {number}, {place}",
        /// What the wheel says; knows `{helix}`, `{mean}` and `{moment}`.
        wheel_summary: "{helix}: hydrophobicity {mean}, moment {moment}",
        /// The switch between the angular and the round tree.
        round: "Round",
        /// The switch between lengths and splits.
        branch_lengths: "Branch lengths",
        /// The switch that sorts the branches.
        ladder: "Sort branches",
        /// The button that opens all branches.
        unfold: "Open all",
        /// What a tree of descent is; knows `{count}`.
        phylogeny_summary: "Tips: {count}",
        /// An ancestor without a name; knows `{count}` and `{names}`.
        clade: "Branch with {count} tips: {names}",
        /// An ancestor with a name; knows `{name}` and `{count}`.
        clade_named: "{name}, {count} tips",
        /// Added when what is below is hidden.
        clade_closed: "closed",
        /// Added for the distance from the root; knows `{length}`.
        from_root: "{length} from the root",
        /// Added for the support of a branch; knows `{support}`.
        support: "support {support}",
        /// What a family is; knows `{count}`, `{generations}` and `{affected}`.
        pedigree_summary: "Persons: {count}, generations: {generations}, affected: {affected}",
        /// The sex of a person.
        female: "female",
        /// The sex of a person.
        male: "male",
        /// The sex of a person.
        sex_unknown: "sex unknown",
        /// A person with the condition.
        affected: "affected",
        /// A person without it.
        unaffected: "unaffected",
        /// A person who can pass it on.
        carrier: "carrier",
        /// A person of whom it is not known.
        condition_unknown: "condition unknown",
        /// A person who has died.
        deceased: "deceased",
        /// The person with whom the study began.
        proband: "proband",
        /// A person who is a twin.
        twin: "twin",
        /// A person who is a twin from the same egg.
        twin_identical: "identical twin",
        /// The children of two persons who are related.
        parents_related: "parents are related",
        /// The name of a file with an alignment.
        file_alignment: "Alignment",
        /// The name of a file with a protein.
        file_membrane: "Membrane protein",
        /// The name of a file with a tree of descent.
        file_phylogeny: "Phylogenetic tree",
        /// The name of a file with a family.
        file_pedigree: "Pedigree",
        /// A column of a file.
        column_name: "Name",
        /// A column of a file.
        column_sequence: "Sequence",
        /// A column of a file.
        column_number: "Number",
        /// A column of a file.
        column_residue: "Residue",
        /// A column of a file.
        column_place: "Place",
        /// A column of a file.
        column_kind: "Type",
        /// A column of a file.
        column_parent: "Parent",
        /// A column of a file.
        column_length: "Branch length",
        /// A column of a file.
        column_support: "Support",
        /// A column of a file.
        column_generation: "Generation",
        /// A column of a file.
        column_sex: "Sex",
        /// A column of a file.
        column_condition: "Condition",
        /// A column of a file.
        column_deceased: "Deceased",
        /// A column of a file.
        column_father: "Parent 1",
        /// A column of a file.
        column_mother: "Parent 2",
    }
}
