use anchor_lang::{prelude::*, Accounts};

use crate::{state::LendingMarket, LendingError};

pub fn process(ctx: Context<UpdateLendingMarketOwner>) -> Result<()> {
    let market = &mut ctx.accounts.lending_market.load_mut()?;

    require!(
        !market.is_immutable(),
        LendingError::OperationNotPermittedMarketImmutable
    );

    market.lending_market_owner = market.lending_market_owner_cached;

    Ok(())
}

#[derive(Accounts)]
pub struct UpdateLendingMarketOwner<'info> {
    lending_market_owner_cached: Signer<'info>,

    #[account(mut, has_one = lending_market_owner_cached)]
    pub lending_market: AccountLoader<'info, LendingMarket>,
}
// chore: touch 1754745961
// chore: touch 1754745961
// chore: touch 1754745961
// chore: touch 1754745961
// chore: touch 1754745962
// chore: touch 1754745963
// chore: touch 1754745963
// chore: touch 1754745966
// chore: touch 1754746033
