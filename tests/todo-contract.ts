import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TodoContract } from "../target/types/todo_contract";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { assert } from "chai";

describe("todo-contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.todoContract as Program<TodoContract>;
  const user = anchor.AnchorProvider.env().wallet;

  const todoId = new anchor.BN(1);
  const content = "My first todo item";

  let todoPda: PublicKey;

  before(() => {
    [todoPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("todo"),
        user.publicKey.toBuffer(),
        todoId.toArrayLike(Buffer, "le", 8)
      ],
      program.programId
    )
  });

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.createTodo(todoId, content)
    .accounts({
      todo: todoPda,
      user: user.publicKey,
      systemProgram: SystemProgram.programId
    } as any)
    .rpc();

    const todoAccount = await program.account.todo.fetch(todoPda);

    assert.equal(todoAccount.owner.toBase58(), user.publicKey.toBase58());
    assert.equal(todoAccount.content, content);
    assert.equal(todoAccount.todoId.toNumber(), todoId.toNumber());
    assert.equal(todoAccount.completed, false);
    console.log("Your transaction signature", tx);
  });

  it("Update todo", async () => {
    const newContent = "Updated todo";

    const tx = await program.methods.updateTodo(true, newContent)
    .accounts({
      todo: todoPda,
      user: user.publicKey,
    } as any)
    .rpc();

    const todoAccount = await program.account.todo.fetch(todoPda);

    assert.equal(todoAccount.content, newContent);
    assert.equal(todoAccount.completed, true);
    console.log("Your transaction signature", tx);
  })
});
