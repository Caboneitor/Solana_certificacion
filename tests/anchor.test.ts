import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { NotesDapp } from "../target/types/notes_dapp";
import { PublicKey, SystemProgram } from "@solana/web3.js";

describe("notes-test", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.NotesDapp as Program<NotesDapp>;
  const wallet = provider.wallet;

  const title = "NotaTest";
  const content = "Hola Mundo";

  const [notePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("note"), wallet.publicKey.toBuffer(), Buffer.from(title)],
    program.programId
  );

  it("1. Crea la nota", async () => {
    await program.methods
      .createNote(title, content)
      .accounts({
        note: notePda,
        user: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    console.log("✅ Creada");
  });

  it("2. Actualiza la nota", async () => {
    const newContent = "Nuevo contenido";
    await program.methods
      .updateNote(newContent) // Solo enviamos el contenido
      .accounts({
        note: notePda,
        user: wallet.publicKey,
        owner: wallet.publicKey,
      })
      .rpc();
    console.log("✅ Actualizada");
  });

  it("3. Borra la nota", async () => {
    await program.methods
      .deleteNote() // Sin argumentos
      .accounts({
        note: notePda,
        user: wallet.publicKey,
      })
      .rpc();
    console.log("✅ Borrada");
  });
});