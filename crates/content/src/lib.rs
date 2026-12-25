//! Every fact shown on the site, in one place.
//!
//! The page generator and the 3D engine both read this crate, so colours and
//! section names can never drift apart.

pub type Rgb = [u8; 3];

/// The colours of one section of the page.
pub struct World {
    pub bg: Rgb,
    pub text: Rgb,
    /// Particles: dim, bright, and the colour that marks what matters.
    pub low: Rgb,
    pub high: Rgb,
    pub hot: Rgb,
    /// 1 for particles that glow, 0 for particles like solid ink.
    pub glow: f32,
}

/// One step of a project's story: a shape for the particles and what it shows.
pub struct Beat {
    pub shape: &'static str,
    pub title: &'static str,
    pub text: &'static str,
}

/// One step of how a project works, shown as a scene.
pub struct Step {
    /// One word for it, set large.
    pub name: &'static str,
    pub title: &'static str,
    pub text: &'static str,
}

const fn step(name: &'static str, title: &'static str, text: &'static str) -> Step {
    Step { name, title, text }
}

pub struct Module {
    pub name: &'static str,
    pub detail: &'static str,
}

pub struct Project {
    pub id: &'static str,
    pub name: &'static str,
    /// For the menu.
    pub short: &'static str,
    /// The name as set on its poster.
    pub lines: &'static [&'static str],
    /// Width of the longest of those lines, in ems of the headline font.
    pub ems: f32,
    pub summary: &'static str,
    pub shape: &'static str,
    pub world: World,
    pub beats: &'static [Beat],
    /// How it works, from beginning to end.
    pub story: &'static [Step],
    pub modules: &'static [Module],
    pub flow_title: &'static str,
    pub flow: &'static [&'static str],
    /// Plain statement of scope and limits.
    pub scope: &'static str,
    pub stack: &'static [&'static str],
    pub repo: Option<&'static str>,
}

pub const NAME: &str = "Abdullah Jobayer";
pub const FULL_NAME: &str = "MD Abdullah Jobayer";
pub const EMAIL: &str = "abdullahjobayernavid@gmail.com";
pub const PHONE: &str = "+880 1305 720286";
pub const PHONE_URI: &str = "tel:+8801305720286";
pub const LINKEDIN: &str = "https://linkedin.com/in/abdullah-jobayer-687451232";
pub const WHATSAPP: &str = "https://wa.me/8801305720286";
pub const GITHUB: &str = "https://github.com/abdullah2323442";
pub const SOURCE: &str = "https://github.com/abdullah2323442/portfolio";
pub const SITE: &str = "https://abdullah2323442.github.io/portfolio/";

/// The opening, the closing and everything that isn't a project.
pub const HOME: World = World {
    bg: [52, 6, 20],
    text: [255, 238, 230],
    low: [214, 44, 62],
    high: [255, 214, 188],
    hot: [255, 122, 66],
    glow: 1.0,
};

/// The day job.
pub const WORK: World = World {
    bg: [255, 198, 38],
    text: [26, 20, 6],
    low: [150, 92, 0],
    high: [48, 34, 8],
    hot: [24, 52, 214],
    glow: 0.0,
};

/// Employer, then what the job is.
pub const JOBS: &[(&str, &str)] = &[
    ("Midas Safety Bangladesh", "Enterprise support agent, since August 2026"),
    ("Ha-Meem Group", "IT support intern for three months, helping more than 60 people"),
];

/// Where he learned it, then what, the latest first.
pub const SCHOOLS: &[(&str, &str)] = &[
    ("Skill Zone", "CCNA and MTCNA training, since June 2026 and ongoing"),
    ("Premier University", "B.Sc. in Computer Science and Engineering, 2021 to 2025"),
    ("Cambrian College", "H.S.C. in science, 2018 to 2020"),
    ("B.A.F Shaheen College", "S.S.C. in science, 2016 to 2018"),
];

/// More of what he studied at university, besides what the ride shows.
pub const SUBJECTS: &[&str] = &[
    "Object-oriented programming",
    "Discrete mathematics",
    "Computer architecture",
    "Microprocessors",
    "Software engineering",
    "Theory of computation",
    "Numerical methods",
    "Statistics and probability",
];

/// The light of one chapter of the ride.
pub struct Look {
    pub sky: Rgb,
    /// The sky near the ground, and everything far away.
    pub haze: Rgb,
    pub sun: Rgb,
    pub grass: Rgb,
    pub path: Rgb,
    pub water: Rgb,
    /// What light and shadow do to every colour.
    pub light: [f32; 3],
    pub shade: [f32; 3],
    pub text: Rgb,
    /// 1 for headlights, stars and fireflies.
    pub night: f32,
    pub rays: f32,
}

/// One stop of the ride through his story so far.
pub struct Chapter {
    pub when: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    /// What he repairs there, in the order he does it. In a class: what he
    /// learns.
    pub jobs: &'static [Job],
    pub look: Look,
}

/// One repair: what somebody reports, and what it says once it works. Or one
/// subject, and what the scene shows about it.
pub struct Job {
    pub problem: &'static str,
    pub fixed: &'static str,
}

const fn job(problem: &'static str, fixed: &'static str) -> Job {
    Job { problem, fixed }
}

/// The chapters in which the ride goes inside: to a class, into a project or
/// to an office.
pub const VISITS: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
/// Those with a class or a project. In the others he repairs something.
pub const CLASSES: [usize; 7] = [0, 1, 2, 3, 5, 6, 8];
/// What is shown in each of those: a project's story by its place in `tales`,
/// or a class, which come after them.
pub const SCENES: [usize; 7] = [5, 4, 3, 2, 0, 6, 1];
/// How long each visit is, and how long he brakes, in chapters.
pub const VISIT: [f32; 9] = [4.7, 3.3, 3.3, 3.8, 2.7, 3.3, 2.9, 5.4, 3.3];
pub const BRAKE: f32 = 0.6;
/// The last chapter is longer: there he parks, repairs his own PC and sits
/// down to write code.
pub const LAST: f32 = 2.8;
/// The whole ride in chapters.
pub const RIDE: f32 = {
    let (mut all, mut i) = (CHAPTERS.len() as f32 - 1.0 + LAST, 0);
    while i < VISITS.len() {
        all += VISIT[i] + BRAKE;
        i += 1;
    }
    all
};

/// How much scrolling one step of a project's story takes, in windows.
pub const STEP: f32 = 0.95;

/// The projects whose story is told in scenes.
pub fn tales() -> impl Iterator<Item = &'static Project> {
    PROJECTS.iter().filter(|p| !p.story.is_empty())
}

const INK: Rgb = [38, 8, 28];

/// From before sunrise to golden light. It starts in the colour of the opening
/// and ends in the colour of the section that follows.
pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        when: "2021",
        title: "I start computer science",
        text: "Premier University, Chattogram. The road ahead is long, so come in and see what I study.",
        jobs: &[
            job("Programming", "Three lines of code, fifteen blocks"),
            job("Digital logic", "The lamp needs both A and B"),
            job("Data structures", "Three looks instead of seven"),
            job("Algorithms", "Smallest first, until all is in order"),
            job("Databases", "Two tables, joined by what they share"),
            job("Operating systems", "One processor, four programs taking turns"),
            job("Computer networks", "A message travels in pieces and arrives whole"),
            job("Artificial intelligence", "It learns what a sick leaf looks like"),
        ],
        look: Look {
            sky: HOME.bg,
            haze: [168, 36, 66],
            sun: [255, 214, 150],
            grass: [58, 96, 84],
            path: [74, 40, 74],
            water: [96, 40, 90],
            light: [0.62, 0.42, 0.62],
            shade: [0.26, 0.12, 0.3],
            text: HOME.text,
            night: 1.0,
            rays: 0.0,
        },
    },
    Chapter {
        when: "2023",
        title: "I build a place to write",
        text: "InkByte, one of my first projects: a blog with likes, comments, private chat and an admin panel.",
        jobs: &[
            job("Write a post", "A title, a picture and categories, then Published"),
            job("Find it", "By title, by category or by likes, without a reload"),
            job("Like it", "One tap, and only the button changes"),
            job("Talk about it", "Comments under the post, private chat beside it"),
            job("Read it in French", "One click switches the home page and the blog"),
        ],
        look: Look {
            sky: [206, 184, 244],
            haze: [255, 206, 204],
            sun: [255, 236, 200],
            grass: [86, 150, 118],
            path: [104, 76, 124],
            water: [196, 166, 226],
            light: [0.94, 0.86, 0.94],
            shade: [0.5, 0.38, 0.68],
            text: INK,
            night: 0.25,
            rays: 0.1,
        },
    },
    Chapter {
        when: "2024",
        title: "I point a camera at sick leaves",
        text: "Photograph a leaf and the app names the likely disease, how sure it is, and what to do.",
        jobs: &[
            job("Take the photo", "The gardener signs in and photographs the sick leaf"),
            job("Check it and send it", "JPG or PNG up to 10 MB, then a copy goes to Plant.id"),
            job("Name the disease", "Each answer says how sure it is"),
            job("Say what to do", "Treatment and prevention, from a language model"),
            job("Keep it private", "Only the gardener can open or delete the scan"),
        ],
        look: Look {
            sky: [255, 170, 150],
            haze: [255, 226, 176],
            sun: [255, 250, 226],
            grass: [96, 178, 96],
            path: [120, 84, 128],
            water: [255, 190, 180],
            light: [1.04, 0.98, 0.94],
            shade: [0.6, 0.4, 0.62],
            text: INK,
            night: 0.0,
            rays: 0.3,
        },
    },
    Chapter {
        when: "2025",
        title: "The university picks my final-year project",
        text: "A system that runs its whole thesis process, selected for deployment at Premier University. I graduate the same year.",
        jobs: &[
            job("Groups come in", "Loaded from an Excel file, with the areas they want"),
            job("Lottery for supervisors", "By area of interest, by rank, or by both"),
            job("Meetings on record", "The supervisor sets the time and marks who came"),
            job("Report handed in", "A PDF or slides, up to 20 MB"),
            job("Corrections on the page", "Written on the PDF, right in the browser"),
            job("Approved", "The final report joins a library anyone can search"),
        ],
        look: Look {
            sky: [118, 206, 236],
            haze: [226, 246, 232],
            sun: [255, 252, 232],
            grass: [104, 190, 84],
            path: [92, 84, 124],
            water: [90, 186, 226],
            light: [1.05, 1.02, 0.97],
            shade: [0.42, 0.48, 0.78],
            text: INK,
            night: 0.0,
            rays: 0.6,
        },
    },
    Chapter {
        when: "3 months",
        title: "I keep more than 60 people working",
        text: "IT support intern at Ha-Meem Group: hardware, software, printers, network.",
        jobs: &[
            job("A PC won’t start", "New memory, and it starts"),
            job("The printer is jammed", "Jam cleared, it prints again"),
        ],
        look: Look {
            sky: [150, 222, 196],
            haze: [255, 244, 198],
            sun: [255, 246, 210],
            grass: [126, 194, 78],
            path: [104, 80, 116],
            water: [96, 196, 204],
            light: [1.06, 1.01, 0.9],
            shade: [0.5, 0.48, 0.7],
            text: INK,
            night: 0.0,
            rays: 0.4,
        },
    },
    Chapter {
        when: "2026",
        title: "A pharmacy puts its notebook away",
        text: "PharmaCore, built for a client: orders, deliveries and accounts in one place, in Bangla.",
        jobs: &[
            job("Write down what’s missing", "Every entry saves itself"),
            job("Order it", "One list becomes an invoice for each supplier"),
            job("Count the goods in", "What didn’t come stays on record"),
            job("Pay", "A mistake gets a correction line, never an edit"),
            job("Work without internet", "Entries wait, and each one counts exactly once"),
        ],
        look: Look {
            sky: [226, 240, 160],
            haze: [255, 250, 214],
            sun: [255, 252, 226],
            grass: [92, 184, 104],
            path: [98, 88, 124],
            water: [120, 206, 196],
            light: [1.05, 1.02, 0.95],
            shade: [0.44, 0.52, 0.66],
            text: INK,
            night: 0.0,
            rays: 0.5,
        },
    },
    Chapter {
        when: "June",
        title: "I go back to class for networks",
        text: "Skill Zone, Chattogram: training for the CCNA and MTCNA exams, since June and still going.",
        jobs: &[
            job("Addresses and subnets", "One network, split into four"),
            job("Switches and VLANs", "One switch, two separate networks"),
            job("Routing", "A link fails, and traffic finds another way"),
            job("Wi-Fi and firewall", "Guests get in, strangers stay out"),
        ],
        look: Look {
            sky: [172, 198, 255],
            haze: [255, 232, 206],
            sun: [255, 250, 232],
            grass: [122, 190, 110],
            path: [98, 84, 130],
            water: [120, 180, 236],
            light: [1.05, 1.0, 0.94],
            shade: [0.5, 0.46, 0.78],
            text: INK,
            night: 0.0,
            rays: 0.5,
        },
    },
    Chapter {
        when: "August",
        title: "I join Midas Safety",
        text: "Enterprise support in Chattogram. Printers, scanners, meeting rooms and the asset list are mine to look after too.",
        jobs: &[
            job("A factory PC won’t start", "New power supply, and it runs"),
            job("A laptop dies unplugged", "New battery fitted"),
            job("Somebody new starts today", "Laptop set up and handed over"),
            job("The network is down", "Cable replaced, link is up"),
            job("Someone can’t sign in", "Account unlocked, VPN works"),
            job("There’s no Wi-Fi here", "New access point is up"),
        ],
        look: Look {
            sky: [255, 186, 92],
            haze: [255, 138, 66],
            sun: [255, 244, 200],
            grass: [196, 170, 48],
            path: [128, 66, 86],
            water: [255, 170, 80],
            light: [1.08, 0.96, 0.78],
            shade: [0.66, 0.34, 0.42],
            text: WORK.text,
            night: 0.0,
            rays: 1.0,
        },
    },
    Chapter {
        when: "October",
        title: "I open a market with many shops",
        text: "One platform for separate businesses: pharmacy wholesale, a shop counter, a public marketplace and more.",
        jobs: &[
            job("Set the price", "The counter, the cart and the invoice always agree"),
            job("Find it in Bangla", "Typing mistakes are fine too"),
            job("Sell the last one", "It’s locked while it’s sold, so it sells once"),
            job("Take bids", "Nobody sees what the others offer"),
            job("Get paid", "However often it’s reported, it counts once"),
        ],
        look: Look {
            sky: [255, 172, 168],
            haze: [255, 216, 160],
            sun: [255, 246, 214],
            grass: [156, 180, 72],
            path: [122, 74, 104],
            water: [255, 186, 166],
            light: [1.07, 0.98, 0.88],
            shade: [0.64, 0.4, 0.52],
            text: INK,
            night: 0.0,
            rays: 0.7,
        },
    },
    Chapter {
        when: "Today",
        title: "It won’t start? I get out and fix it",
        text: "Then I go back to building the software that runs on it.",
        jobs: &[job("My own PC keeps crashing", "New graphics card fitted"), job("Code to write", "Back to building")],
        look: Look {
            sky: WORK.bg,
            haze: [255, 240, 176],
            sun: [255, 250, 220],
            grass: [150, 196, 70],
            path: [116, 78, 104],
            water: [120, 200, 200],
            light: [1.07, 1.0, 0.86],
            shade: [0.6, 0.42, 0.56],
            text: WORK.text,
            night: 0.0,
            rays: 0.8,
        },
    },
];

pub fn world(id: &str) -> &'static World {
    if id == "experience" {
        return &WORK;
    }
    PROJECTS.iter().find(|p| p.id == id).map_or(&HOME, |p| &p.world)
}

const fn m(name: &'static str, detail: &'static str) -> Module {
    Module { name, detail }
}

pub const PROJECTS: &[Project] = &[
    Project {
        id: "pharmacore",
        name: "PharmaCore",
        short: "PharmaCore",
        lines: &["PharmaCore"],
        ems: 7.06,
        summary: "The system a pharmacy uses to order from its suppliers, receive the goods and keep its accounts. It replaces a paper notebook and works in Bangla.",
        shape: "capsule",
        world: World { bg: [0, 54, 49], text: [232, 252, 245], low: [0, 158, 134], high: [206, 255, 236], hot: [255, 190, 60], glow: 1.0 },
        beats: &[],
        story: &[
            step(
                "List",
                "What’s running out?",
                "Staff write what is left on the shelf and how much is needed. Every entry saves itself.",
            ),
            step(
                "Order",
                "One list, an invoice for every supplier",
                "The system sorts the list by supplier and saves the orders in a single transaction: all of them, or none.",
            ),
            step(
                "Receive",
                "The goods are counted in",
                "What came goes on the shelf. What didn’t come stays on record, line by line, as still owed.",
            ),
            step(
                "Pay",
                "Every taka leaves a trace",
                "The real cost is worked out after all the discounts. Payments go into a running account, where a mistake gets a correction line and never an edit.",
            ),
            step(
                "Offline",
                "The internet drops. The work doesn’t.",
                "New entries wait on the device. Once it is back online, the server checks each one again and counts it exactly once.",
            ),
        ],
        modules: &[
            m("Company ordering", "Turns the day’s short list into one invoice per supplier, inside a single transaction. Manual and automatic orders go through the same code, so they can’t follow different rules."),
            m("Order automation", "Works out what to buy from what is needed, what is left, what is on the way and what was bought elsewhere, then rounds up to bonus packs. It waits if someone is still writing, and one switch turns it all off."),
            m("Receiving", "Handles partial deliveries, returns, bonus goods and shortfalls, and tracks what the supplier still owes on every line."),
            m("Purchase costs", "Finds the real cost of a medicine after layered discounts. A pure calculator with no database access, working in whole paisa, with rounding only at fixed steps."),
            m("Rep ledger", "The running account with each supplier’s sales rep. Entries are only ever added: a mistake gets a correction line, not an edit."),
            m("Approvals", "Fifteen kinds of request, from price changes to staff leave, behind one interface and one inbox, each with a record of who decided what."),
            m("Offline mode", "Work done without a connection waits on the device. When it syncs, the server applies each entry exactly once and checks permissions again."),
            m("Bangla search", "Type in Bangla and find a medicine listed in English, even one letter off. Indexed lookups run before any slow scan."),
        ],
        flow_title: "How an automatic order gets placed",
        flow: &[
            "A scheduler checks every minute for suppliers due today.",
            "Safety checks run: the off switch, orders already sent, and anyone still writing.",
            "The planner calculates quantities and skips medicines without reliable data.",
            "Draft lines are saved where staff can see them.",
            "The shared submitter creates the invoice in one transaction and enforces the limits.",
            "The result is logged, and the owner is told if anything was blocked.",
        ],
        scope: "Private client work, deployed and still being developed, so the code isn’t public. Stock is counted by hand at order time unless the owner switches on automatic tracking. The repository holds more than 3,200 automated test methods.",
        stack: &["Laravel 12", "PHP 8.2+", "Inertia 2", "React 18", "Tailwind CSS", "PHPUnit", "mPDF", "GitHub Actions"],
        repo: None,
    },
    Project {
        id: "commerce",
        name: "Multi-sector commerce",
        short: "Commerce",
        lines: &["Multi-sector", "commerce"],
        ems: 7.05,
        summary: "One platform for several separate businesses: pharmacy wholesale, a shop counter, a public marketplace and more. Each has its own people, prices and rules.",
        shape: "sectors",
        world: World { bg: [240, 92, 34], text: [29, 10, 2], low: [134, 34, 4], high: [255, 244, 226], hot: [38, 12, 92], glow: 0.0 },
        beats: &[],
        story: &[
            step(
                "Price",
                "One engine decides every price",
                "The customer, the medicine, the company and the tier go in. The counter, the cart and the invoice always agree.",
            ),
            step(
                "Search",
                "Bangla in, the right product out",
                "The search matches Bangla spelling to English product names, and it forgives typing mistakes.",
            ),
            step(
                "Sell",
                "The last one sells once",
                "Two people want the same box. Selling locks its stock, so the second one can’t buy what is already gone.",
            ),
            step(
                "Bid",
                "Bidders can’t see each other",
                "Each bidder sees only their own bid. The seller sees them all, without names.",
            ),
            step(
                "Pay",
                "A payment counts once",
                "The server checks every payment itself. However many times the gateway reports it, it’s applied a single time.",
            ),
        ],
        modules: &[
            m("Pricing engine", "One set of rules decides every price: a rate for that customer first, then the medicine, the company and the customer’s tier. The counter, cart and invoice always agree."),
            m("Section access", "Eight account types and nine sections. A visitor who can’t use a section is sent home without learning that it exists."),
            m("Stock lots", "Selling locks the stock row, picks a profitable lot first and stops staff from selling at a loss."),
            m("Offline counter", "Retail sales continue without internet. Each sale syncs once by its reference, and conflicts are flagged to the owner."),
            m("Marketplace", "Sellers list goods for approval, with commission, trust limits for new sellers and price offers from buyers."),
            m("Blind bidding", "Bidders see only their own bid. The seller sees every bid, without names."),
            m("Payments", "Gateway payments are validated on the server and applied once, however many times the callback arrives."),
            m("Product search", "Matches Bangla spelling to English product names and tolerates typing mistakes."),
        ],
        flow_title: "How a sale survives a lost connection",
        flow: &[
            "The device keeps a snapshot of medicines and prices, without costs or stock levels.",
            "A sale is saved locally under a temporary reference.",
            "When the connection returns, waiting sales are sent to a rate-limited endpoint.",
            "If the server already knows the reference, it returns the existing invoice.",
            "If not, it validates the sale, applies the discount limits again and records it in one transaction.",
            "Stock or loss conflicts are flagged and the owner is notified.",
        ],
        scope: "In development. Game top-up orders are still fulfilled by hand because no provider is connected. The repository holds more than 2,300 automated test methods.",
        stack: &["Laravel 12", "PHP 8.2+", "Inertia 2", "React 19", "TypeScript", "Tailwind CSS 4", "PHPUnit", "GitHub Actions"],
        repo: Some("https://github.com/abdullah2323442/ecommerce"),
    },
    Project {
        id: "thesis",
        name: "Thesis management",
        short: "Thesis",
        lines: &["Thesis", "management"],
        ems: 7.26,
        summary: "Runs a university’s thesis process: who supervises whom, which reports are waiting, and what the reviewer said. My final-year project, selected for deployment at Premier University.",
        shape: "pages",
        world: World { bg: [22, 38, 158], text: [238, 241, 255], low: [92, 120, 255], high: [228, 234, 255], hot: [255, 214, 74], glow: 1.0 },
        beats: &[],
        story: &[
            step(
                "Groups",
                "The groups come in",
                "An advisor loads them from an Excel file and sets the areas each group wants to work in.",
            ),
            step(
                "Lottery",
                "A lottery finds the supervisor",
                "It goes by area of interest, by rank, or by both. Nobody gets more groups than they have room for, and a preview comes first.",
            ),
            step(
                "Meetings",
                "They meet, and it’s on record",
                "The supervisor schedules each meeting and marks who came.",
            ),
            step(
                "Upload",
                "The students hand in their report",
                "The supervisor opens it for them. They upload a PDF or slides, up to 20 MB.",
            ),
            step(
                "Review",
                "Corrections go right on the page",
                "The supervisor writes on the PDF in the browser and sends the feedback. The students correct it and upload it again.",
            ),
            step(
                "Approve",
                "Approved, and ready to read",
                "The final report joins the library of finished work, where anyone can search for it and download it.",
            ),
        ],
        modules: &[
            m("Supervisor lottery", "Assigns supervisors by area of interest, by ranking in turn, or by both. It respects each supervisor’s capacity and shows a preview first."),
            m("Six workspaces", "Admins, advisors, supervisors, co-supervisors, panel members and students each get their own controllers and screens."),
            m("University sync", "Reads students, supervisors and batches from the university’s APIs through rate-limited routes with set timeouts."),
            m("Report review", "Students upload PDFs or slides. Reviewers write on the PDF in the browser and send feedback until the supervisor finalises it."),
            m("Meetings", "Schedules supervision meetings and records who attended."),
            m("Group import", "Advisors load thesis groups from an Excel file, starting from a template the system provides."),
        ],
        flow_title: "How a report moves to approval",
        flow: &[
            "The supervisor creates the report.",
            "The student uploads a PDF or slides.",
            "A reviewer annotates the file in the browser and sends feedback.",
            "The supervisor finalises the report, ready to download.",
        ],
        scope: "One application, not microservices. Advisor, supervisor, co-supervisor and panel roles share a teacher account type.",
        stack: &["Laravel 12", "PHP 8.2+", "Alpine.js", "Tailwind CSS", "PDF.js", "Maatwebsite Excel"],
        repo: Some("https://github.com/abdullah2323442/thesisrepo-backup"),
    },
    Project {
        id: "plant",
        name: "Plant disease detection",
        short: "Plant disease",
        lines: &["Plant disease", "detection"],
        ems: 7.43,
        summary: "Photograph a sick leaf. Get the likely disease, how sure the system is, and what to do about it.",
        shape: "leaf",
        world: World { bg: [9, 52, 24], text: [238, 250, 226], low: [64, 150, 52], high: [214, 255, 140], hot: [255, 106, 66], glow: 1.0 },
        beats: &[],
        story: &[
            step(
                "Photo",
                "A leaf has spots",
                "The gardener signs in and takes a photo of it.",
            ),
            step(
                "Send",
                "The photo is checked and sent",
                "It has to be a JPG or PNG of at most 10 MB. The system stores it and sends a copy to Plant.id, a plant-health service.",
            ),
            step(
                "Detect",
                "The disease gets a name",
                "Plant.id sends back the likely diseases. Each one comes with how sure it is, so a guess never looks like a fact.",
            ),
            step(
                "Treat",
                "Then comes what to do",
                "The system asks a language model how to treat the disease and prevent it. If the model has no answer, a built-in guide does.",
            ),
            step(
                "Keep",
                "The scan stays private",
                "It’s saved in the gardener’s own history. Nobody else can open it, and deleting it deletes the photo too.",
            ),
        ],
        modules: &[
            m("Leaf scan", "Checks the uploaded photo, sends it to the Plant.id API and reads back diseases with confidence scores and similar images."),
            m("Diagnosis record", "Keeps the full API answer as JSON, so new fields don’t need a database change."),
            m("Treatment advice", "Asks a Hugging Face model for guidance, caches it for a day, and falls back to a built-in knowledge base."),
            m("Private history", "Every scan belongs to one user. Ownership is checked on viewing and deleting, and deleting removes the photo too."),
            m("Help chat", "Answers common questions with keyword rules. It is not an AI model."),
            m("Health checks", "The deploy script runs a health check, and the scheduler repeats it every five minutes."),
        ],
        flow_title: "How a photo becomes a diagnosis",
        flow: &[
            "The user uploads a leaf photo, which is validated and stored.",
            "The Plant.id client encodes it and calls the API.",
            "Treatment advice is added from the model or the knowledge base.",
            "The scan is saved against that user and shown to them.",
        ],
        scope: "It connects existing AI services. I did not train the disease model.",
        stack: &["Laravel 12", "PHP", "Plant.id API", "Hugging Face API", "Guzzle", "Alpine.js", "Tailwind CSS"],
        repo: Some("https://github.com/abdullah2323442/Plant-Disease-Detection"),
    },
    Project {
        id: "inkbyte",
        name: "InkByte",
        short: "InkByte",
        lines: &["InkByte"],
        ems: 4.18,
        summary: "A blogging platform with likes, comments, private chat and a full admin panel, in English and French. An early project, from 2023.",
        shape: "ink",
        world: World { bg: [234, 238, 243], text: [12, 14, 32], low: [12, 14, 32], high: [70, 78, 120], hot: [214, 20, 92], glow: 0.0 },
        beats: &[
        ],
        story: &[
            step(
                "Write",
                "A post gets written",
                "In the admin panel it gets a title, a picture and its categories. Nobody sees it until Published is ticked.",
            ),
            step(
                "Find",
                "Readers find it",
                "They search by title, pick a category or sort by likes. The list changes without a page reload.",
            ),
            step(
                "Like",
                "One tap, one like",
                "It takes an account to like a post. Only the button is redrawn, and a second tap takes the like back.",
            ),
            step(
                "Talk",
                "They talk about it",
                "Comments appear under the post at once. Members can also write to each other in private, with pictures and files.",
            ),
            step(
                "Switch",
                "The same site, in French",
                "One click switches the home page and the blog between English and French.",
            ),
        ],
        modules: &[
            m("Reading feed", "Lists posts with category filters and title search, updating without a page reload."),
            m("Admin panel", "Manages posts, categories, comments and users, with bulk actions and activity widgets."),
            m("Google sign-in", "Members can join with Google, or with a password and two-factor login."),
            m("Live chat", "Private messages with attachments, using the Chatify package over Pusher."),
            m("Comments and likes", "Livewire components save each like and comment without leaving the post."),
            m("Two languages", "The home page and blog switch between English and French."),
        ],
        flow_title: "How a like is saved",
        flow: &[
            "A reader presses the like button, a Livewire component.",
            "The server checks they are signed in.",
            "The like is added to or removed from the link between user and post.",
            "Only the button is redrawn, with the new count.",
        ],
        scope: "An early project, from 2023. Chat comes from an existing package that I integrated.",
        stack: &["Laravel 10", "Livewire 3", "Filament 3", "Jetstream", "Socialite", "Pusher", "Tailwind CSS"],
        repo: Some("https://github.com/abdullah2323442/InkByte"),
    },
];

/// Skill group, then the tools in it. Only what the projects above or the CV back up.
pub const SKILLS: &[(&str, &[&str])] = &[
    (
        "IT support",
        &["Active Directory", "Group Policy", "Windows", "VPN and MFA", "PC and laptop repair", "Printers", "iTop"],
    ),
    ("Networking", &["Cisco switches", "PoE access points", "LAN cabling", "Subnetting"]),
    ("Backend", &["PHP 8", "Laravel 10 to 12", "Eloquent", "Livewire", "Filament", "Scheduled jobs"]),
    ("Frontend", &["React", "TypeScript", "Inertia", "Blade", "Alpine.js", "Tailwind CSS", "Vite"]),
    ("Data", &["MySQL and MariaDB", "SQLite", "Excel import and export", "PDF generation"]),
    ("Integrations", &["REST APIs", "Google sign-in", "Pusher", "Plant.id", "Hugging Face"]),
    (
        "Reliability",
        &["PHPUnit", "Offline sync", "Row locking and transactions", "Role-based access", "GitHub Actions"],
    ),
    ("This site", &["Rust", "WebAssembly", "WebGL2", "GLSL"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Rgb) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    }

    #[test]
    fn text_is_readable_in_every_world() {
        for w in PROJECTS.iter().map(|p| &p.world).chain([&HOME, &WORK]) {
            let (a, b) = (luminance(w.bg), luminance(w.text));
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(contrast >= 5.0, "{:?} on {:?} is only {contrast:.1}:1", w.text, w.bg);
        }
    }

    #[test]
    fn every_chapter_is_readable_against_its_sky() {
        for c in CHAPTERS {
            for back in [c.look.sky, c.look.haze] {
                let (a, b) = (luminance(back), luminance(c.look.text));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(contrast >= 4.5, "{}: {contrast:.1}:1", c.title);
            }
        }
    }

    #[test]
    fn classes_are_visits_and_every_visit_has_a_list() {
        assert!(CLASSES.iter().all(|c| VISITS.contains(c)));
        for (chapter, scene) in CLASSES.into_iter().zip(SCENES) {
            assert!(tales().nth(scene).is_none_or(|p| p.story.len() == CHAPTERS[chapter].jobs.len()));
        }
        assert!(VISITS.iter().all(|c| !CHAPTERS[*c].jobs.is_empty()));
    }

    #[test]
    fn project_ids_are_unique() {
        for (i, p) in PROJECTS.iter().enumerate() {
            assert!(PROJECTS[i + 1..].iter().all(|q| q.id != p.id));
        }
    }
}
