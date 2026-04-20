#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// =======================
// STRUCT NOTE (UPGRADE)
// =======================
#[contracttype]
#[derive(Clone, Debug)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub content: String,
    pub status: bool,        // false = belum selesai, true = selesai
    pub priority: u32,       // 1 = low, 2 = medium, 3 = high
}

// =======================
// STORAGE KEY
// =======================
const NOTE_DATA: Symbol = symbol_short!("NOTE_DATA");

// =======================
// CONTRACT
// =======================
#[contract]
pub struct NotesContract;

#[contractimpl]
impl NotesContract {

    // =======================
    // GET NOTES
    // =======================
    pub fn get_notes(env: Env) -> Vec<Note> {
        return env
            .storage()
            .instance()
            .get(&NOTE_DATA)
            .unwrap_or(Vec::new(&env));
    }

    // =======================
    // CREATE NOTE (DITAMBAH PRIORITY)
    // =======================
    pub fn create_note(env: Env, title: String, content: String, priority: u32) -> String {
        
        let mut notes: Vec<Note> = env
            .storage()
            .instance()
            .get(&NOTE_DATA)
            .unwrap_or(Vec::new(&env));

        let note = Note {
            id: env.prng().gen::<u64>(),
            title,
            content,
            status: false,
            priority,
        };

        notes.push_back(note);

        env.storage().instance().set(&NOTE_DATA, &notes);

        return String::from_str(&env, "Note berhasil ditambahkan");
    }

    // =======================
    // UPDATE STATUS (FITUR BARU 🔥)
    // =======================
    pub fn mark_done(env: Env, id: u64) -> String {

        let mut notes: Vec<Note> = env
            .storage()
            .instance()
            .get(&NOTE_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..notes.len() {
            let mut note = notes.get(i).unwrap();

            if note.id == id {
                note.status = true;

                notes.set(i, note);

                env.storage().instance().set(&NOTE_DATA, &notes);

                return String::from_str(&env, "Note selesai!");
            }
        }

        return String::from_str(&env, "Note tidak ditemukan");
    }

    // =======================
    // DELETE NOTE
    // =======================
    pub fn delete_note(env: Env, id: u64) -> String {

        let mut notes: Vec<Note> = env
            .storage()
            .instance()
            .get(&NOTE_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..notes.len() {
            if notes.get(i).unwrap().id == id {
                notes.remove(i);

                env.storage().instance().set(&NOTE_DATA, &notes);

                return String::from_str(&env, "Note berhasil dihapus");
            }
        }

        return String::from_str(&env, "Note tidak ditemukan");
    }
}

mod test;