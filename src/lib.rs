use anchor_lang::prelude::*;

// ID del programa (Asegúrate de que coincida con el de tu pestaña 'Deploy')
declare_id!("");

#[program]
pub mod notes_dapp {
    use super::*;

    /// Función para crear una nueva nota.
    pub fn create_note(
        ctx: Context<CreateNote>,
        title: String,
        content: String,
    ) -> Result<()> {
        // Verificaciones de seguridad manuales
        require!(!title.is_empty(), ErrorCode::EmptyTitle);
        require!(title.len() <= 50, ErrorCode::TitleTooLong);

        let note = &mut ctx.accounts.note;
        
        // Guardado de datos usando set_inner (más limpio)
        note.set_inner(Note {
            owner: ctx.accounts.user.key(),
            title: title.clone(),
            content,
            bump: ctx.bumps.note,
            created_at: Clock::get()?.unix_timestamp,
        });

        msg!("Nota '{}' creada exitosamente", title);
        Ok(())
    }

    /// Función para actualizar el contenido. 
    /// El título no se cambia porque es parte de la semilla de la PDA.
    pub fn update_note(
        ctx: Context<UpdateNote>,
        new_content: String,
    ) -> Result<()> {
        let note = &mut ctx.accounts.note;
        
        note.content = new_content;
        msg!("Nota '{}' actualizada", note.title);
        Ok(())
    }

    /// Función para borrar la nota y recuperar los lamports.
    pub fn delete_note(_ctx: Context<DeleteNote>) -> Result<()> { 
        msg!("Nota eliminada exitosamente");
        Ok(())
    }
}

/////////////////////////// ESTRUCTURAS DE DATOS ///////////////////////////

#[account]
#[derive(InitSpace)] // Calcula automáticamente el espacio necesario (+8 del discriminador)
pub struct Note {
    pub owner: Pubkey,       // 32 bytes

    #[max_len(50)]           
    pub title: String,       // 4 (prefix) + 50 bytes

    #[max_len(500)]          
    pub content: String,     // 4 (prefix) + 500 bytes

    pub bump: u8,            // 1 byte
    pub created_at: i64,     // 8 bytes
}

/////////////////////////// CONTEXTOS DE CUENTAS ///////////////////////////

#[derive(Accounts)]
#[instruction(title: String)] // Necesario para usar 'title' en las semillas (seeds)
pub struct CreateNote<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = 8 + Note::INIT_SPACE, 
        seeds = [b"note", user.key().as_ref(), title.as_bytes()],
        bump
    )]
    pub note: Account<'info, Note>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateNote<'info> {
    #[account(
        mut,
        // Usamos note.title.as_bytes() porque el título ya vive en la cuenta
        seeds = [b"note", user.key().as_ref(), note.title.as_bytes()],
        bump = note.bump,
        has_one = owner @ ErrorCode::Unauthorized // Valida que note.owner == owner.key()
    )]
    pub note: Account<'info, Note>,

    pub user: Signer<'info>,

    /// Esta cuenta se usa para la validación has_one
    pub owner: SystemAccount<'info>, 
}

#[derive(Accounts)]
pub struct DeleteNote<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        close = user, // Cierra la cuenta y envía el SOL al 'user'
        seeds = [b"note", user.key().as_ref(), note.title.as_bytes()],
        bump = note.bump,
        constraint = note.owner == user.key() @ ErrorCode::Unauthorized
    )]
    pub note: Account<'info, Note>,
}

/////////////////////////// ERRORES ///////////////////////////

#[error_code]
pub enum ErrorCode {
    #[msg("El título no puede estar vacío")]
    EmptyTitle,
    #[msg("Título muy largo (max 50)")]
    TitleTooLong,
    #[msg("No estás autorizado para realizar esta acción")]
    Unauthorized,
}