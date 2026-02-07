use anchor_lang::prelude::*;
use mpl_core::{
    ID as CORE_PROGRAM_ID, instructions::{ UpdateV2CpiBuilder}, types::UpdateAuthority
};

use crate::{error::MPLXCoreError, state::CollectionAuthority};

#[derive(Accounts)]
pub struct UpdateNft<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut)]
    /// CHECK: This will be checked by core
    pub asset: UncheckedAccount<'info>,
    #[account(
        mut,
        constraint = collection.owner == &CORE_PROGRAM_ID @ MPLXCoreError::InvalidCollection,
        constraint = !collection.data_is_empty() @ MPLXCoreError::CollectionNotInitialized
    )]
    /// CHECK: This will also be checked by core
    pub collection: UncheckedAccount<'info>,
    #[account(
        seeds = [b"collection_authority", collection.key().as_ref()],
        bump = collection_authority.bump,
    )]
    pub collection_authority: Account<'info, CollectionAuthority>,
    #[account(address = CORE_PROGRAM_ID)]
    /// CHECK: This will also be checked by core
    pub core_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>


}

impl<'info> UpdateNft<'info> {
    pub fn update_nft(
        &mut self,
        new_name: Option<String>,
        new_uri: Option<String>,
        new_collection:Option<&AccountInfo<'info>>,  
        new_update_authority: Option<UpdateAuthority>
    ) -> Result<()> {
        
        let signer_seeds: &[&[&[u8]]] = &[&[
            b"collection_authority",
            &self.collection.key().to_bytes(),
            &[self.collection_authority.bump]
        ]];

        let asset_info = self.asset.to_account_info();
        let collection_info = self.collection.to_account_info();
        let user_info = self.user.to_account_info();
        let authority_info = self.collection_authority.to_account_info();
        let core_program_info = self.core_program.to_account_info();

        let mut builder = UpdateV2CpiBuilder::new(&core_program_info);
        builder
            .asset(&asset_info)
            .collection(Some(&collection_info))
            .payer(&user_info)
            .authority(Some(&authority_info))
            .new_collection(new_collection);
        
        if let Some(update_authority) = new_update_authority {
            builder.new_update_authority(update_authority);
        }
        if let Some(new_uri) = new_uri {
            builder.new_uri(new_uri);
        }

        if let Some(new_name) = new_name {
            builder.new_name(new_name);
        }

        builder.invoke_signed(signer_seeds)?;

        Ok(())
    }
}