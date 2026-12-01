use std::process;

use anyhow::Result;
use clap::Parser;
use sciimg::path;

use mru::{
    m20::fetch::M20Fetch as M20FetchClient,
    remotequery::{self, FetchError},
    util,
};

use crate::subs::runnable::RunnableSubcommand;

pb_create!();

#[derive(Parser, Debug, Clone)]
#[command(author, version, about = "Fetch raw Mars2020 images", long_about = None)]
pub struct M20Fetch {
    #[arg(long, short, help = "Mars2020 Camera Instrument(s)", num_args = 1..)]
    camera: Vec<String>,

    #[arg(long, short = 's', help = "Mission Sol")]
    sol: Option<u32>,

    #[arg(long, short = 'm', help = "Starting Mission Sol")]
    minsol: Option<u32>,

    #[arg(long, short = 'M', help = "Ending Mission Sol")]
    maxsol: Option<u32>,

    #[arg(long, short = 'l', help = "Don't download, only list results")]
    list: bool,

    #[arg(long, short = 't', help = "Download thumbnails in the results")]
    thumbnails: bool,

    #[arg(long, short = 'N', help = "Max number of results")]
    num: Option<usize>,

    #[arg(long, short = 'p', help = "Results page (starts at 1)")]
    page: Option<u8>,

    #[arg(long, short = 'f', help = "filter on image id", num_args = 1..)]
    filter: Option<Vec<String>>,

    #[arg(long, short = 'I', help = "List instruments")]
    instruments: bool,

    #[arg(long, short = 'e', help = "Only movie frames")]
    movie: bool,

    #[arg(long, short, help = "Output directory")]
    output: Option<std::path::PathBuf>,

    #[arg(long, short = 'n', help = "Only new images. Skipped processed images.")]
    new: bool,

    #[arg(long, short = 'P', help = "Product type codes (ECM, EBY, etc)", num_args = 1..)]
    product_types: Option<Vec<String>>,
}

impl RunnableSubcommand for M20Fetch {
    async fn run(&self) -> Result<()> {
        pb_set_print!();

        let client = M20FetchClient::new();

        let im: util::InstrumentMap = remotequery::get_instrument_map(&client).unwrap();
        if self.instruments {
            im.print_instruments();
            process::exit(0);
        }

        let sol: i32 = match self.sol {
            Some(s) => s as i32,
            None => -1,
        };

        let minsol = match self.minsol {
            Some(s) => {
                if sol >= 0 {
                    sol
                } else {
                    s as i32
                }
            }
            None => {
                if sol >= 0 {
                    sol
                } else {
                    100000
                }
            }
        };

        let maxsol = match self.maxsol {
            Some(s) => {
                if sol >= 0 {
                    sol
                } else {
                    s as i32
                }
            }
            None => {
                if sol >= 0 {
                    sol
                } else {
                    -100000_i32
                }
            }
        };

        let num_per_page = match self.num {
            Some(n) => n as i32,
            None => 100,
        };

        let page = self.page.map(|p| p as i32);

        let search = match &self.filter {
            Some(s) => s.clone(),
            None => vec![],
        };

        let output = match &self.output {
            Some(s) => String::from(s.as_os_str().to_str().unwrap()),
            None => path::cwd(),
        };

        let camera_ids_res = im.find_remote_instrument_names_fromlist(&self.camera);
        let cameras = match camera_ids_res {
            Err(_e) => {
                error!("Invalid camera instrument(s) specified");
                process::exit(1);
            }
            Ok(v) => v,
        };

        let product_types = self.product_types.clone().unwrap_or_default();

        match remotequery::perform_fetch(
            &client,
            &remotequery::RemoteQuery {
                cameras,
                num_per_page,
                page,
                minsol,
                maxsol,
                thumbnails: self.thumbnails,
                movie_only: self.movie,
                list_only: self.list,
                search,
                only_new: self.new,
                product_types,
                output_path: output,
                start_date: None,
                end_date: None,
                filter: None,
                filter_num: None,
                filter_wavelenth: None,
            },
            |total| pb_set_length!(total),
            |_| pb_inc!(),
            self.num,
        )
        .await
        {
            Ok(_) => info!("Done"),
            Err(FetchError::SkippingFile) => info!("Not downloading images. Done"),
            Err(why) => warn!("Error: {}", why),
        };

        Ok(())
    }
}
