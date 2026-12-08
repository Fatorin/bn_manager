# BN_MANAGER
[![en](https://img.shields.io/badge/Lang-English-red.svg)](https://github.com/fatorin/bn_manager/blob/master/README.md)
[![zh-tw](https://img.shields.io/badge/Lang-正體中文-blue.svg)](https://github.com/fatorin/bn_manager/blob/master/README.zh-tw.md)

BN_MANAGER is a management tool designed for [PVPGN](https://github.com/pvpgn/pvpgn-server) (Player vs Player Gaming Network), providing an intuitive interface to monitor and manage the Battle.net gaming environment.

## Features Overview

- **Room Monitoring**: Real-time view of active rooms — games hosted by [ghostpp-rs](https://github.com/Fatorin/ghostpp-rs) bots are read straight from each bot's `/status` endpoint (`bot_status_urls`, with players and game phase), and the remaining PVPGN rooms are listed separately without the bot games
- **Map Management**: Specific players can upload custom maps through a hidden page
- **Account Integration**:
    - Register and link Battle.net accounts via Discord
    - Securely modify account passwords
    - Player reporting system

### Discord Commands

Players can use the following commands in the Discord channel:
- `/register` - Register a new account
- `/find_account` - Find an account
- `/forget_password` - Reset forgotten password
- `/report` - Report a player. Required: the match, the reported player, a category, and a detailed description; a screenshot is optional.
  The match is picked from a list of games in progress or finished within the last 12 hours, as reported by the bots in `bot_status_urls`, and the player from that game's players (leavers included). Games are saved to the `recent_games` table, so they survive a restart. `/report` needs `bot_status_urls`: while it is empty, every report is refused with a message to contact an administrator.
  The report is posted to the report channel without the reporter's name. The category, player, match and screenshot are public there; the reporter and the description are visible only to administrators.

Administrators holding any of the roles listed in `discord_admin_role_ids` can additionally use:
- `/admin_register` - Create an account with a randomly generated password (the reply is visible only to the admin), and record the creator in the `admin_created_accounts` table.
- `/admin_find_account` - Look up an account from a Discord user, or a Discord user from an account name. Fill in exactly one of the two options.
  Only accounts players created with `/register` are found; accounts made with `/admin_register` are not linked to Discord.
- `/admin_find_report` - Show who filed a report and its full description, by report number. The "Details (admin only)" button under each report in the report channel shows the same, visible only to the admin who pressed it.
  These commands, and that button, are not available while `discord_admin_role_ids` is empty.

## Usage Instructions

Please follow the configuration in the `settings.toml` file to use this tool. Ensure all necessary parameters are correctly set.

## License

BN_MANAGER is licensed under the MIT License.
