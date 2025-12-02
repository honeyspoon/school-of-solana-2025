//-------------------------------------------------------------------------------
///
/// TASK: Implement the add comment functionality for the Twitter program
///
/// Requirements:
/// - Validate that comment content doesn't exceed maximum length
/// - Initialize a new comment account with proper PDA seeds
/// - Set comment fields: content, author, parent tweet, and bump
/// - Use content hash in PDA seeds for unique comment identification
///
///-------------------------------------------------------------------------------
use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;

use crate::errors::TwitterError;
use crate::states::*;

pub fn add_comment(ctx: Context<AddCommentContext>, comment_content: String) -> Result<()> {
    if comment_content.len() > CONTENT_LENGTH {
        return Err(TwitterError::CommentTooLong.into());
    }
    let comment_author = ctx.accounts.comment_author.key();
    let parent_tweet = ctx.accounts.tweet.key();
    let content = comment_content;
    let bump = ctx.bumps.comment;
    let comment = Comment {
        comment_author,
        parent_tweet,
        content,
        bump,
    };

    ctx.accounts.comment.set_inner(comment);

    Ok(())
}

#[derive(Accounts)]
#[instruction(comment_content: String)]
pub struct AddCommentContext<'info> {
    #[account(mut)]
    pub comment_author: Signer<'info>,
    #[account(
        init,
        payer = comment_author,
        space = 8 + Comment::INIT_SPACE,
        seeds =
            [
                COMMENT_SEED.as_bytes(),
                comment_author.key().as_ref(),
                {hash(comment_content.as_bytes()).to_bytes().as_ref()},
                tweet.key().as_ref()
            ],
        bump
    )]
    pub comment: Account<'info, Comment>,
    pub tweet: Account<'info, Tweet>,
    pub system_program: Program<'info, System>,
}
