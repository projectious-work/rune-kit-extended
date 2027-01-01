//! The pages `alignment`, `membrane`, `phylogeny` and `pedigree`: notations of biology
//! (`biological-notation@v1`). The sequences and the crossings of the membrane are the ones that UniProt
//! lists under P69905, P01958, P68871, P02062, P02185, P02208 and P02945; the ages of the apes and
//! monkeys are rounded. The family is made up.

use rune::El;
use rune_kit_extended::model::biology::{Alignment, Membrane, Pedigree, Phylogeny};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::biology::{
    AlignmentState, MembraneState, NotationView, PedigreeState, PhylogenyState,
};

use super::pages::Page;
use super::patterns::button;
use super::written::{self, COLUMN_ROWS, EDIT, Kind, Written};
use super::{Gallery, export, layout, phone};

/// Six globins of 141 to 153 residues, placed below each other, in FASTA.
const GLOBINS: &str = "\
>Human-α
---------VLSPADKTNVKAAWGKVGA--HAGEYGAEALER
MFLSFPTTKTYFPHF-DLS-----HGSAQVKGHGKKVADALT
NAVAHVDDMPNALSALSDLHAHKLRVDPVNFKLLSHCLLVTL
AAHLPAEFTPAVHASLDKFLASVSTVLTSKYR-------
>Horse-α
---------VLSAADKTNVKAAWSKVGG--HAGEYGAEALER
MFLGFPTTKTYFPHF-DLS-----HGSAQVKAHGKKVGDALT
LAVGHLDDLPGALSNLSDLHAHKLRVDPVNFKLLSHCLLSTL
AVHLPNDFTPAVHASLDKFLSSVSTVLTSKYR-------
>Human-β
--------VHLTPEEKSAVTALWGKV----NVDEVGGEALGR
LLVVYPWTQRFFESFGDLSTPDAVMGNPKVKAHGKKVLGAFS
DGLAHLDNLKGTFATLSELHCDKLHVDPENFRLLGNVLVCVL
AHHFGKEFTPPVQAAYQKVVAGVANALAHKYH-------
>Horse-β
--------VQLSGEEKAAVLALWDKV----NEEEVGGEALGR
LLVVYPWTQRFFDSFGDLSNPGAVMGNPKVKAHGKKVLHSFG
EGVHHLDNLKGTFAALSELHCDKLHVDPENFRLLGNVLVVVL
ARHFGKDFTPELQASYQKVVAGVANALAHKYH-------
>Whale-myoglobin
---------VLSEGEWQLVLHVWAKVEA--DVAGHGQDILIR
LFKSHPETLEKFDRFKHLKTEAEMKASEDLKKHGVTVLTALG
AILKK-KGHHEAELKPLAQSHATKHKIPIKYLEFISEAIIHV
LHSRHPGDFGADAQGAMNKALELFRKDIAAKYKELGYQG
>Lamprey-globin
PIVDTGSVAPLSAAEKTKIRSAWAPVYS--TYETSGVDILVK
FFTSTPAAQEFFPKFKGLTTADQLKKSADVRWHAERIINAVN
DAVASMDDTEKMSMKLRDLSGKHAKSFQVDPQYFKVLAAVIA
DTVAAG---------DAGFEKLMSMICILLRSAY-----
";

/// Bacteriorhodopsin, which crosses the membrane of salt-loving archaea seven times.
const PUMP: &str = "\
>Bacteriorhodopsin
QAQITGRPEWIWLALGTALMGLGTLYFLVKGMGVSDPDAK
KFYAITTLVPAIAFTMYLSMLLGYGLTMVPFGGEQNPIYW
ARYADWLFTTPLLLLDLALLVDADQGTILALVGADGIMIG
TGLVGALTKVYSYRFVWWAISTAAMLYILYVLFFGFTSKA
ESMRPEVASTFKVLRNVTVVLWSAYPVVWLIGSEGAGIVP
LNIETLLFMVLDVSAKVGFGLILLRSRAIFGEAEAPEPSA
GDGAAATSD
topology: o10-29i44-62o79-96i108-127o135-154i173-191o204-223i
";

/// Lengths in millions of years, in Newick.
const PRIMATES: &str = "\
((((((((Homo_sapiens:6.5,
  (Pan_troglodytes:2, Pan_paniscus:2)Pan:4.5
  )Hominini:2.5,
  Gorilla_gorilla:9)Homininae:7,
  (Pongo_abelii:1, Pongo_pygmaeus:1)Pongo:15
  )Hominidae:4,
  (Hylobates_lar:7,
  Symphalangus_syndactylus:7)Hylobatidae:13
  )Hominoidea:9,
  ((Macaca_mulatta:12, Papio_anubis:12
  )Papionini:6,
  Colobus_guereza:18)Cercopithecidae:11
  )Catarrhini:14,
  ((Callithrix_jacchus:19, Saimiri_sciureus:19
  )Cebidae:3,
  Ateles_geoffroyi:22)Platyrrhini:21
  )Simiiformes:26,
  Carlito_syrichta:69)Haplorhini:5,
(Lemur_catta:59,
  (Loris_tardigradus:37, Otolemur_garnettii:37
  )Lorisiformes:22)Strepsirrhini:15
)Primates;
";

/// A made-up family, a line for each person and each couple.
const FAMILY: &str = "\
Alma female carrier deceased note \"1912 to 1990\"
Bruno male deceased note \"1908 to 1981\"
Clara female carrier note \"born 1936\"
David male note \"born 1931\"
Emil male carrier note \"born 1939\"
Frida female note \"born 1941\"
Greta female note \"born 1944\"
Hugo male carrier note \"born 1962\"
Ines female note \"born 1965\"
Jana female carrier note \"born 1967\"
Kurt male note \"born 1970\"
Lina female affected proband note \"born 1994\"
Mats male affected deceased note \"1996 to 2011\"
Nele female note \"born 1999\"
Nora female note \"born 1999\"
Child unknown unclear

Bruno + Alma: Clara, Emil, Greta
David + Clara: Ines, Hugo
Emil + Frida: Jana, Kurt
Hugo + Jana related: Lina, Mats, Nele, Nora, Child
twins identical: Nele, Nora
";

/// The tips of the large tree.
const MANY: u32 = 4_096;

static SEQUENCES: Kind<Alignment> = Kind {
    label: "Sequences in FASTA",
    read: |text| Alignment::parse(text).map_err(|error| error.mistake(text, &str::to_owned)),
    suggest: |text, caret| Alignment::suggest(text, caret, &str::to_owned),
    hints: |_| Alignment::hints(&str::to_owned),
};
static PROTEIN: Kind<Membrane> = Kind {
    label: "Protein with its crossings",
    read: |text| Membrane::read(text).map_err(|error| error.mistake(text, &str::to_owned)),
    suggest: |text, caret| Membrane::suggest(text, caret, &str::to_owned),
    hints: |_| Membrane::hints(&str::to_owned),
};
static TREE: Kind<Phylogeny> = Kind {
    label: "Tree in Newick",
    read: |text| Phylogeny::parse(text).map_err(|error| error.mistake(text, &str::to_owned)),
    suggest: |text, caret| Phylogeny::suggest(text, caret, &str::to_owned),
    hints: |_| Phylogeny::hints(&str::to_owned),
};
static PERSONS: Kind<Pedigree> = Kind {
    label: "Persons and couples",
    read: |text| Pedigree::read(text).map_err(|error| error.mistake(&str::to_owned)),
    suggest: |text, caret| Pedigree::suggest(text, caret, &str::to_owned),
    hints: |_| Pedigree::hints(&str::to_owned),
};

/// The state of the pages.
pub struct Biology {
    globins: AlignmentState,
    sequences: Written<Alignment>,
    pump: MembraneState,
    protein: Written<Membrane>,
    descent: PhylogenyState,
    /// The tree of the primates, and the large one once it was shown.
    trees: [Option<Written<Phylogeny>>; 2],
    large: bool,
    family: PedigreeState,
    persons: Written<Pedigree>,
}

/// A made-up tree whose branches split evenly.
fn many(count: u32, first: u32) -> String {
    let length = 1 + (first * 7 + count) % 9;
    if count == 1 {
        return format!("Sample_{}:{length}", first + 1);
    }
    let half = count / 2;
    let (one, other) = (many(half, first), many(count - half, first + half));
    format!("({one},{other}):{length}")
}

impl Biology {
    /// The pages as they are first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Biology> {
        let mut sequences = Written::new(&SEQUENCES, GLOBINS).with_help();
        let mut protein = Written::new(&PROTEIN, PUMP).with_help();
        let mut tree = Written::new(&TREE, PRIMATES).with_help();
        let mut persons = Written::new(&PERSONS, FAMILY).with_help();
        Some(Biology {
            globins: AlignmentState::new("globins", sequences.read()?).with_logo(true),
            sequences,
            pump: MembraneState::new("pump", protein.read()?),
            protein,
            descent: PhylogenyState::new("descent", tree.read()?),
            trees: [Some(tree), None],
            large: false,
            family: PedigreeState::new("family", persons.read()?),
            persons,
        })
    }

    fn change_tree(&mut self) {
        self.large = !self.large;
        if self.large && self.trees[1].is_none() {
            self.trees[1] = Some(Written::new(&TREE, many(MANY, 0) + ";"));
        }
        self.grow();
    }

    fn tree(&mut self) -> Option<&mut Written<Phylogeny>> {
        self.trees[usize::from(self.large)].as_mut()
    }

    /// Draws the text of the tree that is shown.
    fn grow(&mut self) {
        if let Some(tree) = self.tree().and_then(Written::read) {
            self.descent.set_phylogeny(tree);
        }
    }
}

/// The state of the pages, which ask only while it is there.
fn own(g: &Gallery) -> &Biology {
    g.biology.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Biology {
    g.biology.as_mut().unwrap_or_else(|| unreachable!())
}

/// One of the four pages.
pub(super) fn page(state: &Gallery, k: &Kit, page: Page) -> El {
    let Some(biology) = &state.biology else {
        return rune::col();
    };
    macro_rules! shown {
        ($name:literal, $field:ident) => {{
            let view = NotationView::new($name, |g| &own(g).$field, |g| &mut own_mut(g).$field)
                .build_in(state, k, &mut state.layers.borrow_mut());
            export::on(state, k, stringify!($field), |g| &own(g).$field, view)
        }};
    }
    // The text beside the drawing, which is drawn anew with each change.
    macro_rules! text {
        ($key:literal, $written:ident, $state:ident, $set:ident) => {{
            let changed = |g: &mut Gallery| {
                let own = own_mut(g);
                if let Some(value) = own.$written.read() {
                    own.$state.$set(value);
                }
            };
            written::editor(
                state,
                k,
                (concat!($key, "/source"), COLUMN_ROWS),
                &biology.$written,
                |g| Some(&mut own_mut(g).$written),
                changed,
            )
        }};
    }
    let (controls, note, view) = match page {
        Page::Alignment => {
            let note = "Globins that carry oxygen in the blood and in muscles";
            (None, note, shown!("Globins", globins))
        }
        Page::Membrane => {
            let note = "Bacteriorhodopsin; lysine 216 holds the retinal that catches the light";
            (None, note, shown!("Bacteriorhodopsin", pump))
        }
        Page::Phylogeny => {
            let label = if biology.large {
                "Show the primates"
            } else {
                "Show 4,096 samples"
            };
            let change = button(k, "descent-large", label, |g| own_mut(g).change_tree());
            let note = if biology.large {
                "A made-up tree"
            } else {
                "Lengths in millions of years, rounded"
            };
            (
                Some(layout::controls(k, [change])),
                note,
                shown!("Tree", descent),
            )
        }
        _ => (
            None,
            "A made-up family with a recessive condition",
            shown!("Family", family),
        ),
    };
    let note = layout::status(k, "biology-note", note);
    let text = match page {
        Page::Alignment => text!("globins", sequences, globins, set_alignment),
        Page::Membrane => text!("pump", protein, pump, set_protein),
        Page::Phylogeny => tree(state, k, biology),
        _ => text!("family", persons, family, set_pedigree),
    };
    let side = Some(written::column(k, "biology/side", [text]));
    let view = layout::panel(k, view);
    if !phone::compact(k).on {
        return layout::told(k, controls, note, view, side);
    }
    let page = layout::work_with(k, EDIT, controls, view, side);
    if phone::compact(k).aside {
        return page;
    }
    page.child(note)
}

/// The text of the tree that is shown.
fn tree(state: &Gallery, k: &Kit, biology: &Biology) -> El {
    let Some(own) = &biology.trees[usize::from(biology.large)] else {
        return rune::col();
    };
    let key = if biology.large { "large" } else { "descent" };
    let key = format!("{key}/source");
    written::editor(
        state,
        k,
        (&key, COLUMN_ROWS),
        own,
        |g| own_mut(g).tree(),
        |g| own_mut(g).grow(),
    )
}
