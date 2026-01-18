use anchor_lang::prelude::*;

declare_id!("5mmHReaQDYh1es2hBV1wo3WZGyoXrwupeEDNBq6NMH2E");

#[program]
pub mod todo_contract {
    use super::*;

    pub fn create_todo(
        ctx: Context<CreateTodo>,
        todo_id: u64,
        content: String
    ) -> Result<()> {

        let todo_account = &mut ctx.accounts.todo;
        todo_account.owner = ctx.accounts.user.key();
        todo_account.content = content;
        todo_account.todo_id = todo_id;
        todo_account.completed = false;

        Ok(())
    }

    pub fn update_todo(
        ctx: Context<UpdateTodo>,
        completed: bool,
        new_content: String
    ) -> Result<()> {

        let todo_account = &mut ctx.accounts.todo;

        require!(
            todo_account.owner == ctx.accounts.user.key(),
            TodoError::Unauthorized
        );
        todo_account.content = new_content;
        todo_account.completed = completed;

        Ok(())
    }

    pub fn delete_todo(
        _ctx: Context<DeleteTodo>
    ) -> Result<()> {
        require!(
            _ctx.accounts.todo.owner == _ctx.accounts.user.key(),
            TodoError::Unauthorized
        );
        Ok(())
    }
}

#[account]
pub struct Todo {
    pub owner: Pubkey,
    pub content: String,
    pub todo_id: u64,
    pub completed: bool
}



#[error_code]
pub enum TodoError {
    #[msg("You are not authorized to perform this action")]
    Unauthorized,
}

#[derive(Accounts)]
#[instruction(todo_id: u64, content: String)] // Use for validation
pub struct CreateTodo<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 4 + content.len() + 8 + 1,
        seeds = [
            b"todo",
            user.key().as_ref(),
            &todo_id.to_le_bytes()
        ],
        bump
    )]
    pub todo: Account<'info, Todo>,

    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
pub struct UpdateTodo<'info> {
    #[account(
        mut,
        seeds = [
            b"todo",
            user.key().as_ref(),
            &todo.todo_id.to_le_bytes()
        ],
        bump
    )]
    pub todo: Account<'info, Todo>,

    pub user: Signer<'info>
}

#[derive(Accounts)]

pub struct DeleteTodo<'info> {
    #[account(
        mut,
        close = user,
        seeds = [
            b"todo",
            user.key().as_ref(),
            &todo.todo_id.to_le_bytes()
        ],
        bump
    )]
    pub todo: Account<'info, Todo>,

    #[account(mut)]
    pub user: Signer<'info>
}


