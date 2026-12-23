//! # Common::Test::IPCVocabulary: dispatch vocabulary vs the channel registry
//!
//! ## Contract
//!
//! - `EveryVocabularyConstantThatNamesAChannelMatchesItsWire`: every
//!   `Store::Vocabulary::IPC` constant whose name (underscores removed,
//!   case-insensitive) matches a `Common::IPC::Channel::Enum` variant MUST hold
//!   that variant's `AsStr()` wire (mechanism: the `Constants` table and the
//!   normalized-name lookup, with `Aliases` for the one channel whose spellings
//!   differ).
//! - `MUST` keep the 405 shared wire strings identical in both files: the
//!   channel registry owns them and `Store::Vocabulary::IPC` mirrors them for
//!   Mountain and Rest dispatch (mechanism: the `Shared` count and equality
//!   against `Matched`).
//! - `MUST` keep `Store::Vocabulary::IPC` values unique and non-empty
//!   (mechanism: `BTreeSet` over `Constants`).
//!
//! ## Limits
//!
//! - `Store` sits below `Common`, so `Store::Vocabulary::IPC` cannot import
//!   `Channel`; `Channel.rs`'s `Variant => "wire"` rows are also read at source
//!   level by `Derive::Channel::Extract` and
//!   `Mountain::Lower::Protocol::Channel::Declared`, which require string
//!   literals. This test guards value parity; it does not remove the two
//!   declarations.
//! - `Constants` is an explicit mirror of the `Store::Vocabulary::IPC`
//!   constants: a new constant is covered once listed here.
//!
//! Because: a channel wire declared once in `Channel.rs` and once in
//! `Vocabulary.rs` can drift silently; pinning every shared value makes the
//! duplicate spelling fail at test time instead of on the wire.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::collections::BTreeSet;

use Common::IPC::Channel::Enum;

/// Every `Store::Vocabulary::IPC` constant, as `(name, value)`.
const Constants:&[(&str, &str)] = &[
	("Mountain_Invoke", Store::Vocabulary::IPC::Mountain_Invoke),
	("Diagnostic_Log", Store::Vocabulary::IPC::Diagnostic_Log),
	("Lifecycle_Advance_Phase", Store::Vocabulary::IPC::Lifecycle_Advance_Phase),
	("Extensions_Set_Disabled", Store::Vocabulary::IPC::Extensions_Set_Disabled),
	("Lifecycle_Get_Phase", Store::Vocabulary::IPC::Lifecycle_Get_Phase),
	("Lifecycle_When_Phase", Store::Vocabulary::IPC::Lifecycle_When_Phase),
	("Lifecycle_Set_Phase", Store::Vocabulary::IPC::Lifecycle_Set_Phase),
	("Lifecycle_Request_Shutdown", Store::Vocabulary::IPC::Lifecycle_Request_Shutdown),
	("Extensions_Activate", Store::Vocabulary::IPC::Extensions_Activate),
	("Extensions_Download", Store::Vocabulary::IPC::Extensions_Download),
	("Extensions_Get", Store::Vocabulary::IPC::Extensions_Get),
	("Extensions_Get_All", Store::Vocabulary::IPC::Extensions_Get_All),
	("Extensions_Get_Core_Translation", Store::Vocabulary::IPC::Extensions_Get_Core_Translation),
	("Extensions_Get_Extensions", Store::Vocabulary::IPC::Extensions_Get_Extensions),
	("Extensions_Get_Extensions_Control_Manifest", Store::Vocabulary::IPC::Extensions_Get_Extensions_Control_Manifest),
	("Extensions_Get_Installed", Store::Vocabulary::IPC::Extensions_Get_Installed),
	("Extensions_Get_Manifest", Store::Vocabulary::IPC::Extensions_Get_Manifest),
	("Extensions_Get_Recommendations", Store::Vocabulary::IPC::Extensions_Get_Recommendations),
	("Extensions_Get_Uninstalled", Store::Vocabulary::IPC::Extensions_Get_Uninstalled),
	("Extensions_Install", Store::Vocabulary::IPC::Extensions_Install),
	("Extensions_Is_Active", Store::Vocabulary::IPC::Extensions_Is_Active),
	("Extensions_Query", Store::Vocabulary::IPC::Extensions_Query),
	("Extensions_Reinstall", Store::Vocabulary::IPC::Extensions_Reinstall),
	("Extensions_Reset_Pinned_State_For_All_User_Extensions", Store::Vocabulary::IPC::Extensions_Reset_Pinned_State_For_All_User_Extensions),
	("Extensions_Scan_System_Extensions", Store::Vocabulary::IPC::Extensions_Scan_System_Extensions),
	("Extensions_Scan_User_Extensions", Store::Vocabulary::IPC::Extensions_Scan_User_Extensions),
	("Extensions_Search", Store::Vocabulary::IPC::Extensions_Search),
	("Extensions_Uninstall", Store::Vocabulary::IPC::Extensions_Uninstall),
	("Extensions_Update_Metadata", Store::Vocabulary::IPC::Extensions_Update_Metadata),
	("Git_Cancel", Store::Vocabulary::IPC::Git_Cancel),
	("Git_Checkout", Store::Vocabulary::IPC::Git_Checkout),
	("Git_Clone", Store::Vocabulary::IPC::Git_Clone),
	("Git_Exec", Store::Vocabulary::IPC::Git_Exec),
	("Git_Fetch", Store::Vocabulary::IPC::Git_Fetch),
	("Git_Is_Available", Store::Vocabulary::IPC::Git_Is_Available),
	("Git_Pull", Store::Vocabulary::IPC::Git_Pull),
	("Git_Push", Store::Vocabulary::IPC::Git_Push),
	("Git_Rev_List_Count", Store::Vocabulary::IPC::Git_Rev_List_Count),
	("Git_Rev_Parse", Store::Vocabulary::IPC::Git_Rev_Parse),
	("History_Can_Go_Back", Store::Vocabulary::IPC::History_Can_Go_Back),
	("History_Can_Go_Forward", Store::Vocabulary::IPC::History_Can_Go_Forward),
	("History_Clear", Store::Vocabulary::IPC::History_Clear),
	("History_Get_Stack", Store::Vocabulary::IPC::History_Get_Stack),
	("History_Go_Back", Store::Vocabulary::IPC::History_Go_Back),
	("History_Go_Forward", Store::Vocabulary::IPC::History_Go_Forward),
	("History_Push", Store::Vocabulary::IPC::History_Push),
	("Label_Get_Base", Store::Vocabulary::IPC::Label_Get_Base),
	("Label_Get_Uri", Store::Vocabulary::IPC::Label_Get_Uri),
	("Label_Get_Workspace", Store::Vocabulary::IPC::Label_Get_Workspace),
	("Output_Append_Line", Store::Vocabulary::IPC::Output_Append_Line),
	("Output_Clear", Store::Vocabulary::IPC::Output_Clear),
	("Output_Create", Store::Vocabulary::IPC::Output_Create),
	("Output_Dispose", Store::Vocabulary::IPC::Output_Dispose),
	("Output_Replace", Store::Vocabulary::IPC::Output_Replace),
	("Output_Show", Store::Vocabulary::IPC::Output_Show),
	("Search_Cancel", Store::Vocabulary::IPC::Search_Cancel),
	("Search_Clear_Cache", Store::Vocabulary::IPC::Search_Clear_Cache),
	("Search_File_Search", Store::Vocabulary::IPC::Search_File_Search),
	("Search_Find_Files", Store::Vocabulary::IPC::Search_Find_Files),
	("Search_Find_In_Files", Store::Vocabulary::IPC::Search_Find_In_Files),
	("Search_On_Did_Change_Result", Store::Vocabulary::IPC::Search_On_Did_Change_Result),
	("Search_Search_File", Store::Vocabulary::IPC::Search_Search_File),
	("Search_Search_Text", Store::Vocabulary::IPC::Search_Search_Text),
	("Search_Text_Search", Store::Vocabulary::IPC::Search_Text_Search),
	("Themes_Get_Active", Store::Vocabulary::IPC::Themes_Get_Active),
	("Themes_List", Store::Vocabulary::IPC::Themes_List),
	("Themes_Set", Store::Vocabulary::IPC::Themes_Set),
	("Workspaces_Enter_Workspace", Store::Vocabulary::IPC::Workspaces_Enter_Workspace),
	("Workspaces_Get_Dirty_Workspaces", Store::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces),
	("Workspaces_Get_Folders", Store::Vocabulary::IPC::Workspaces_Get_Folders),
	("Workspaces_Get_Name", Store::Vocabulary::IPC::Workspaces_Get_Name),
	("Workspaces_Get_Recently_Opened", Store::Vocabulary::IPC::Workspaces_Get_Recently_Opened),
	("Workspaces_Get_Work_Space_Name", Store::Vocabulary::IPC::Workspaces_Get_Work_Space_Name),
	("Workspaces_Get_Workspace", Store::Vocabulary::IPC::Workspaces_Get_Workspace),
	("Workspaces_Get_Workspace_Folders", Store::Vocabulary::IPC::Workspaces_Get_Workspace_Folders),
	("Workspaces_Get_Workspace_Identifier", Store::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier),
	("Workspaces_On_Did_Change_Workspace_Folders", Store::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Folders),
	("Workspaces_On_Did_Change_Workspace_Name", Store::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Name),
	("Workspaces_Remove_Folder", Store::Vocabulary::IPC::Workspaces_Remove_Folder),
	("Workspaces_Remove_Recently_Opened", Store::Vocabulary::IPC::Workspaces_Remove_Recently_Opened),
	("Workspaces_Remove_Work_Space_Folders", Store::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders),
	("Auth_Create_Session", Store::Vocabulary::IPC::Auth_Create_Session),
	("Auth_Get_Sessions", Store::Vocabulary::IPC::Auth_Get_Sessions),
	("Auth_Remove_Session", Store::Vocabulary::IPC::Auth_Remove_Session),
	("Auth_Validate_Token", Store::Vocabulary::IPC::Auth_Validate_Token),
	("Browser_View_Close_Dev_Tools", Store::Vocabulary::IPC::Browser_View_Close_Dev_Tools),
	("Browser_View_Get_Browser_Views", Store::Vocabulary::IPC::Browser_View_Get_Browser_Views),
	("Browser_View_Open_Dev_Tools", Store::Vocabulary::IPC::Browser_View_Open_Dev_Tools),
	("Browser_View_Update_Configuration", Store::Vocabulary::IPC::Browser_View_Update_Configuration),
	("Browser_View_Update_Keybindings", Store::Vocabulary::IPC::Browser_View_Update_Keybindings),
	("Browser_View_Update_Theme", Store::Vocabulary::IPC::Browser_View_Update_Theme),
	("Cocoon_Extension_Host_Message", Store::Vocabulary::IPC::Cocoon_Extension_Host_Message),
	("Commands_Execute", Store::Vocabulary::IPC::Commands_Execute),
	("Commands_Execute_Command", Store::Vocabulary::IPC::Commands_Execute_Command),
	("Commands_Get_All", Store::Vocabulary::IPC::Commands_Get_All),
	("Commands_Get_Commands", Store::Vocabulary::IPC::Commands_Get_Commands),
	("Commands_On_Did_Execute_Command", Store::Vocabulary::IPC::Commands_On_Did_Execute_Command),
	("Commands_On_Did_Register_Command", Store::Vocabulary::IPC::Commands_On_Did_Register_Command),
	("Commands_Register_Command", Store::Vocabulary::IPC::Commands_Register_Command),
	("Commands_Unregister_Command", Store::Vocabulary::IPC::Commands_Unregister_Command),
	("Configuration_Get", Store::Vocabulary::IPC::Configuration_Get),
	("Configuration_Get_Value", Store::Vocabulary::IPC::Configuration_Get_Value),
	("Configuration_Inspect", Store::Vocabulary::IPC::Configuration_Inspect),
	("Configuration_Lookup", Store::Vocabulary::IPC::Configuration_Lookup),
	("Configuration_On_Did_Change", Store::Vocabulary::IPC::Configuration_On_Did_Change),
	("Configuration_Update", Store::Vocabulary::IPC::Configuration_Update),
	("Configuration_Update_Value", Store::Vocabulary::IPC::Configuration_Update_Value),
	("Debug_Add_Breakpoints", Store::Vocabulary::IPC::Debug_Add_Breakpoints),
	("Debug_Get_Breakpoints", Store::Vocabulary::IPC::Debug_Get_Breakpoints),
	("Debug_Get_Sessions", Store::Vocabulary::IPC::Debug_Get_Sessions),
	("Debug_Remove_Breakpoints", Store::Vocabulary::IPC::Debug_Remove_Breakpoints),
	("Debug_Start_Debugging", Store::Vocabulary::IPC::Debug_Start_Debugging),
	("Debug_Stop_Debugging", Store::Vocabulary::IPC::Debug_Stop_Debugging),
	("Decorations_Clear", Store::Vocabulary::IPC::Decorations_Clear),
	("Decorations_Get", Store::Vocabulary::IPC::Decorations_Get),
	("Decorations_Get_Many", Store::Vocabulary::IPC::Decorations_Get_Many),
	("Decorations_Set", Store::Vocabulary::IPC::Decorations_Set),
	("Diagnostic_Get_Boot_Marks", Store::Vocabulary::IPC::Diagnostic_Get_Boot_Marks),
	("Editor_Reveal_Range", Store::Vocabulary::IPC::Editor_Reveal_Range),
	("Encryption_Decrypt", Store::Vocabulary::IPC::Encryption_Decrypt),
	("Encryption_Encrypt", Store::Vocabulary::IPC::Encryption_Encrypt),
	("Env_As_External_Uri", Store::Vocabulary::IPC::Env_As_External_Uri),
	("Env_Resolve_External_Uri", Store::Vocabulary::IPC::Env_Resolve_External_Uri),
	("Environment_Get", Store::Vocabulary::IPC::Environment_Get),
	("Extension_Host_Starter_Create_Extension_Host", Store::Vocabulary::IPC::Extension_Host_Starter_Create_Extension_Host),
	("Extension_Host_Starter_Get_Exit_Info", Store::Vocabulary::IPC::Extension_Host_Starter_Get_Exit_Info),
	("Extension_Host_Starter_Kill", Store::Vocabulary::IPC::Extension_Host_Starter_Kill),
	("Extension_Host_Starter_Start", Store::Vocabulary::IPC::Extension_Host_Starter_Start),
	("Extension_Host_Starter_Wait_For_Exit", Store::Vocabulary::IPC::Extension_Host_Starter_Wait_For_Exit),
	("Extensionhostdebugservice_Attach_Session", Store::Vocabulary::IPC::Extensionhostdebugservice_Attach_Session),
	("Extensionhostdebugservice_Close", Store::Vocabulary::IPC::Extensionhostdebugservice_Close),
	("Extensionhostdebugservice_Reload", Store::Vocabulary::IPC::Extensionhostdebugservice_Reload),
	("Extensionhostdebugservice_Terminate_Session", Store::Vocabulary::IPC::Extensionhostdebugservice_Terminate_Session),
	("Extension_Lock_Acquire", Store::Vocabulary::IPC::Extension_Lock_Acquire),
	("Extension_Lock_Release", Store::Vocabulary::IPC::Extension_Lock_Release),
	("File_Clone_File", Store::Vocabulary::IPC::File_Clone_File),
	("File_Close", Store::Vocabulary::IPC::File_Close),
	("File_Copy", Store::Vocabulary::IPC::File_Copy),
	("File_Delete", Store::Vocabulary::IPC::File_Delete),
	("File_Exists", Store::Vocabulary::IPC::File_Exists),
	("File_Mkdir", Store::Vocabulary::IPC::File_Mkdir),
	("File_Move", Store::Vocabulary::IPC::File_Move),
	("File_Open", Store::Vocabulary::IPC::File_Open),
	("File_Read", Store::Vocabulary::IPC::File_Read),
	("File_Read_Binary", Store::Vocabulary::IPC::File_Read_Binary),
	("File_Read_File", Store::Vocabulary::IPC::File_Read_File),
	("File_Readdir", Store::Vocabulary::IPC::File_Readdir),
	("File_Realpath", Store::Vocabulary::IPC::File_Realpath),
	("File_Rename", Store::Vocabulary::IPC::File_Rename),
	("File_Stat", Store::Vocabulary::IPC::File_Stat),
	("File_Unwatch", Store::Vocabulary::IPC::File_Unwatch),
	("File_Watch", Store::Vocabulary::IPC::File_Watch),
	("File_Write", Store::Vocabulary::IPC::File_Write),
	("File_Write_Binary", Store::Vocabulary::IPC::File_Write_Binary),
	("File_Write_File", Store::Vocabulary::IPC::File_Write_File),
	("File_Managed_Settings_Get_Managed_Settings", Store::Vocabulary::IPC::File_Managed_Settings_Get_Managed_Settings),
	("File_Managed_Settings_Get_Raw_Managed_Settings", Store::Vocabulary::IPC::File_Managed_Settings_Get_Raw_Managed_Settings),
	("Keybinding_Add", Store::Vocabulary::IPC::Keybinding_Add),
	("Keybinding_Evaluate_When", Store::Vocabulary::IPC::Keybinding_Evaluate_When),
	("Keybinding_Get_All", Store::Vocabulary::IPC::Keybinding_Get_All),
	("Keybinding_Lookup", Store::Vocabulary::IPC::Keybinding_Lookup),
	("Keybinding_Remove", Store::Vocabulary::IPC::Keybinding_Remove),
	("Keybinding_Resolve", Store::Vocabulary::IPC::Keybinding_Resolve),
	("Language_Cancel_Request", Store::Vocabulary::IPC::Language_Cancel_Request),
	("Language_Get_Languages", Store::Vocabulary::IPC::Language_Get_Languages),
	("Language_Prepare_Call_Hierarchy", Store::Vocabulary::IPC::Language_Prepare_Call_Hierarchy),
	("Language_Prepare_Type_Hierarchy", Store::Vocabulary::IPC::Language_Prepare_Type_Hierarchy),
	("Language_Provide_Call_Hierarchy_Incoming_Calls", Store::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Incoming_Calls),
	("Language_Provide_Call_Hierarchy_Outgoing_Calls", Store::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Outgoing_Calls),
	("Language_Provide_Inline_Completions", Store::Vocabulary::IPC::Language_Provide_Inline_Completions),
	("Language_Provide_Linked_Editing_Ranges", Store::Vocabulary::IPC::Language_Provide_Linked_Editing_Ranges),
	("Language_Provide_Type_Hierarchy_Subtypes", Store::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Subtypes),
	("Language_Provide_Type_Hierarchy_Supertypes", Store::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Supertypes),
	("Languages_Get_All", Store::Vocabulary::IPC::Languages_Get_All),
	("Languages_Get_Encoded_Language_Id", Store::Vocabulary::IPC::Languages_Get_Encoded_Language_Id),
	("Languages_Get_Languages", Store::Vocabulary::IPC::Languages_Get_Languages),
	("Local_Pty_Acknowledge_Data_Event", Store::Vocabulary::IPC::Local_Pty_Acknowledge_Data_Event),
	("Local_Pty_Attach_To_Process", Store::Vocabulary::IPC::Local_Pty_Attach_To_Process),
	("Local_Pty_Create_Process", Store::Vocabulary::IPC::Local_Pty_Create_Process),
	("Local_Pty_Detach_From_Process", Store::Vocabulary::IPC::Local_Pty_Detach_From_Process),
	("Local_Pty_Dispose", Store::Vocabulary::IPC::Local_Pty_Dispose),
	("Local_Pty_Free_Port_Kill_Process", Store::Vocabulary::IPC::Local_Pty_Free_Port_Kill_Process),
	("Local_Pty_Get_Backend_OS", Store::Vocabulary::IPC::Local_Pty_Get_Backend_OS),
	("Local_Pty_Get_Default_System_Shell", Store::Vocabulary::IPC::Local_Pty_Get_Default_System_Shell),
	("Local_Pty_Get_Environment", Store::Vocabulary::IPC::Local_Pty_Get_Environment),
	("Local_Pty_Get_Latency", Store::Vocabulary::IPC::Local_Pty_Get_Latency),
	("Local_Pty_Get_Performance_Marks", Store::Vocabulary::IPC::Local_Pty_Get_Performance_Marks),
	("Local_Pty_Get_Profiles", Store::Vocabulary::IPC::Local_Pty_Get_Profiles),
	("Local_Pty_Get_Revived_Pty_New_Id", Store::Vocabulary::IPC::Local_Pty_Get_Revived_Pty_New_Id),
	("Local_Pty_Get_Terminal_Layout_Info", Store::Vocabulary::IPC::Local_Pty_Get_Terminal_Layout_Info),
	("Local_Pty_Input", Store::Vocabulary::IPC::Local_Pty_Input),
	("Local_Pty_Install_Auto_Reply", Store::Vocabulary::IPC::Local_Pty_Install_Auto_Reply),
	("Local_Pty_List_Processes", Store::Vocabulary::IPC::Local_Pty_List_Processes),
	("Local_Pty_Orphan_Question_Reply", Store::Vocabulary::IPC::Local_Pty_Orphan_Question_Reply),
	("Local_Pty_Process_Binary", Store::Vocabulary::IPC::Local_Pty_Process_Binary),
	("Local_Pty_Reduce_Connection_Grace_Time", Store::Vocabulary::IPC::Local_Pty_Reduce_Connection_Grace_Time),
	("Local_Pty_Refresh_Property", Store::Vocabulary::IPC::Local_Pty_Refresh_Property),
	("Local_Pty_Resize", Store::Vocabulary::IPC::Local_Pty_Resize),
	("Local_Pty_Revive_Terminal_Processes", Store::Vocabulary::IPC::Local_Pty_Revive_Terminal_Processes),
	("Local_Pty_Serialize_Terminal_State", Store::Vocabulary::IPC::Local_Pty_Serialize_Terminal_State),
	("Local_Pty_Set_Active", Store::Vocabulary::IPC::Local_Pty_Set_Active),
	("Local_Pty_Set_Cwd", Store::Vocabulary::IPC::Local_Pty_Set_Cwd),
	("Local_Pty_Set_Interacted", Store::Vocabulary::IPC::Local_Pty_Set_Interacted),
	("Local_Pty_Set_Shell_Integration_Active", Store::Vocabulary::IPC::Local_Pty_Set_Shell_Integration_Active),
	("Local_Pty_Set_Terminal_Layout_Info", Store::Vocabulary::IPC::Local_Pty_Set_Terminal_Layout_Info),
	("Local_Pty_Shell_Execution_End", Store::Vocabulary::IPC::Local_Pty_Shell_Execution_End),
	("Local_Pty_Shell_Execution_Start", Store::Vocabulary::IPC::Local_Pty_Shell_Execution_Start),
	("Local_Pty_Shutdown", Store::Vocabulary::IPC::Local_Pty_Shutdown),
	("Local_Pty_Spawn", Store::Vocabulary::IPC::Local_Pty_Spawn),
	("Local_Pty_Start", Store::Vocabulary::IPC::Local_Pty_Start),
	("Local_Pty_Uninstall_All_Auto_Replies", Store::Vocabulary::IPC::Local_Pty_Uninstall_All_Auto_Replies),
	("Local_Pty_Update_Icon", Store::Vocabulary::IPC::Local_Pty_Update_Icon),
	("Local_Pty_Update_Property", Store::Vocabulary::IPC::Local_Pty_Update_Property),
	("Local_Pty_Update_Title", Store::Vocabulary::IPC::Local_Pty_Update_Title),
	("Local_Pty_Write", Store::Vocabulary::IPC::Local_Pty_Write),
	("Log_Create_Logger", Store::Vocabulary::IPC::Log_Create_Logger),
	("Log_Register_Logger", Store::Vocabulary::IPC::Log_Register_Logger),
	("Logger_Create_Logger", Store::Vocabulary::IPC::Logger_Create_Logger),
	("Logger_Critical", Store::Vocabulary::IPC::Logger_Critical),
	("Logger_Debug", Store::Vocabulary::IPC::Logger_Debug),
	("Logger_Deregister_Logger", Store::Vocabulary::IPC::Logger_Deregister_Logger),
	("Logger_Error", Store::Vocabulary::IPC::Logger_Error),
	("Logger_Flush", Store::Vocabulary::IPC::Logger_Flush),
	("Logger_Get_Level", Store::Vocabulary::IPC::Logger_Get_Level),
	("Logger_Get_Registered_Loggers", Store::Vocabulary::IPC::Logger_Get_Registered_Loggers),
	("Logger_Info", Store::Vocabulary::IPC::Logger_Info),
	("Logger_Log", Store::Vocabulary::IPC::Logger_Log),
	("Logger_Register_Logger", Store::Vocabulary::IPC::Logger_Register_Logger),
	("Logger_Set_Level", Store::Vocabulary::IPC::Logger_Set_Level),
	("Logger_Set_Visibility", Store::Vocabulary::IPC::Logger_Set_Visibility),
	("Logger_Trace", Store::Vocabulary::IPC::Logger_Trace),
	("Logger_Warn", Store::Vocabulary::IPC::Logger_Warn),
	("Menubar_Update_Menubar", Store::Vocabulary::IPC::Menubar_Update_Menubar),
	("Model_Close", Store::Vocabulary::IPC::Model_Close),
	("Model_Get", Store::Vocabulary::IPC::Model_Get),
	("Model_Get_All", Store::Vocabulary::IPC::Model_Get_All),
	("Model_Open", Store::Vocabulary::IPC::Model_Open),
	("Model_Revert", Store::Vocabulary::IPC::Model_Revert),
	("Model_Set_Encoding", Store::Vocabulary::IPC::Model_Set_Encoding),
	("Model_Set_Readonly", Store::Vocabulary::IPC::Model_Set_Readonly),
	("Model_Update_Content", Store::Vocabulary::IPC::Model_Update_Content),
	("Native_Open_External", Store::Vocabulary::IPC::Native_Open_External),
	("Native_Show_Item_In_Folder", Store::Vocabulary::IPC::Native_Show_Item_In_Folder),
	("Native_Host_Close_Window", Store::Vocabulary::IPC::Native_Host_Close_Window),
	("Native_Host_Exit", Store::Vocabulary::IPC::Native_Host_Exit),
	("Native_Host_Find_Free_Port", Store::Vocabulary::IPC::Native_Host_Find_Free_Port),
	("Native_Host_Focus_Window", Store::Vocabulary::IPC::Native_Host_Focus_Window),
	("Native_Host_Get_Active_Window_Id", Store::Vocabulary::IPC::Native_Host_Get_Active_Window_Id),
	("Native_Host_Get_Current_Thermal_State", Store::Vocabulary::IPC::Native_Host_Get_Current_Thermal_State),
	("Native_Host_Get_Cursor_Screen_Point", Store::Vocabulary::IPC::Native_Host_Get_Cursor_Screen_Point),
	("Native_Host_Get_Environment_Paths", Store::Vocabulary::IPC::Native_Host_Get_Environment_Paths),
	("Native_Host_Get_OS_Color_Scheme", Store::Vocabulary::IPC::Native_Host_Get_OS_Color_Scheme),
	("Native_Host_Get_OS_Properties", Store::Vocabulary::IPC::Native_Host_Get_OS_Properties),
	("Native_Host_Get_OS_Statistics", Store::Vocabulary::IPC::Native_Host_Get_OS_Statistics),
	("Native_Host_Get_OS_Virtual_Machine_Hint", Store::Vocabulary::IPC::Native_Host_Get_OS_Virtual_Machine_Hint),
	("Native_Host_Get_Process_Id", Store::Vocabulary::IPC::Native_Host_Get_Process_Id),
	("Native_Host_Get_System_Idle_State", Store::Vocabulary::IPC::Native_Host_Get_System_Idle_State),
	("Native_Host_Get_System_Idle_Time", Store::Vocabulary::IPC::Native_Host_Get_System_Idle_Time),
	("Native_Host_Get_Web_Socket_Config", Store::Vocabulary::IPC::Native_Host_Get_Web_Socket_Config),
	("Native_Host_Get_Window_Count", Store::Vocabulary::IPC::Native_Host_Get_Window_Count),
	("Native_Host_Get_Windows", Store::Vocabulary::IPC::Native_Host_Get_Windows),
	("Native_Host_Has_Clipboard", Store::Vocabulary::IPC::Native_Host_Has_Clipboard),
	("Native_Host_Has_WSL_Feature_Installed", Store::Vocabulary::IPC::Native_Host_Has_WSL_Feature_Installed),
	("Native_Host_Install_Shell_Command", Store::Vocabulary::IPC::Native_Host_Install_Shell_Command),
	("Native_Host_Is_Admin", Store::Vocabulary::IPC::Native_Host_Is_Admin),
	("Native_Host_Is_Full_Screen", Store::Vocabulary::IPC::Native_Host_Is_Full_Screen),
	("Native_Host_Is_Maximized", Store::Vocabulary::IPC::Native_Host_Is_Maximized),
	("Native_Host_Is_On_Battery_Power", Store::Vocabulary::IPC::Native_Host_Is_On_Battery_Power),
	("Native_Host_Is_Port_Free", Store::Vocabulary::IPC::Native_Host_Is_Port_Free),
	("Native_Host_Is_Power_Save_Blocker_Started", Store::Vocabulary::IPC::Native_Host_Is_Power_Save_Blocker_Started),
	("Native_Host_Is_Running_Under_ARM64_Translation", Store::Vocabulary::IPC::Native_Host_Is_Running_Under_ARM64_Translation),
	("Native_Host_Is_Window_Always_On_Top", Store::Vocabulary::IPC::Native_Host_Is_Window_Always_On_Top),
	("Native_Host_Kill_Process", Store::Vocabulary::IPC::Native_Host_Kill_Process),
	("Native_Host_Load_Certificates", Store::Vocabulary::IPC::Native_Host_Load_Certificates),
	("Native_Host_Lookup_Authorization", Store::Vocabulary::IPC::Native_Host_Lookup_Authorization),
	("Native_Host_Lookup_Kerberos_Authorization", Store::Vocabulary::IPC::Native_Host_Lookup_Kerberos_Authorization),
	("Native_Host_Maximize_Window", Store::Vocabulary::IPC::Native_Host_Maximize_Window),
	("Native_Host_Merge_All_Window_Tabs", Store::Vocabulary::IPC::Native_Host_Merge_All_Window_Tabs),
	("Native_Host_Minimize_Window", Store::Vocabulary::IPC::Native_Host_Minimize_Window),
	("Native_Host_Move_Item_To_Trash", Store::Vocabulary::IPC::Native_Host_Move_Item_To_Trash),
	("Native_Host_Move_Window_Tab_To_New_Window", Store::Vocabulary::IPC::Native_Host_Move_Window_Tab_To_New_Window),
	("Native_Host_Move_Window_Top", Store::Vocabulary::IPC::Native_Host_Move_Window_Top),
	("Native_Host_New_Window_Tab", Store::Vocabulary::IPC::Native_Host_New_Window_Tab),
	("Native_Host_Notify_Ready", Store::Vocabulary::IPC::Native_Host_Notify_Ready),
	("Native_Host_On_Did_Change_Maximize_State", Store::Vocabulary::IPC::Native_Host_On_Did_Change_Maximize_State),
	("Native_Host_Open_Agents_Window", Store::Vocabulary::IPC::Native_Host_Open_Agents_Window),
	("Native_Host_Open_Auxiliary_Window", Store::Vocabulary::IPC::Native_Host_Open_Auxiliary_Window),
	("Native_Host_Open_Dev_Tools", Store::Vocabulary::IPC::Native_Host_Open_Dev_Tools),
	("Native_Host_Open_Dev_Tools_Window", Store::Vocabulary::IPC::Native_Host_Open_Dev_Tools_Window),
	("Native_Host_Open_External", Store::Vocabulary::IPC::Native_Host_Open_External),
	("Native_Host_Pick_File_And_Open", Store::Vocabulary::IPC::Native_Host_Pick_File_And_Open),
	("Native_Host_Pick_File_Folder_And_Open", Store::Vocabulary::IPC::Native_Host_Pick_File_Folder_And_Open),
	("Native_Host_Pick_Folder_And_Open", Store::Vocabulary::IPC::Native_Host_Pick_Folder_And_Open),
	("Native_Host_Pick_Workspace_And_Open", Store::Vocabulary::IPC::Native_Host_Pick_Workspace_And_Open),
	("Native_Host_Position_Window", Store::Vocabulary::IPC::Native_Host_Position_Window),
	("Native_Host_Quit", Store::Vocabulary::IPC::Native_Host_Quit),
	("Native_Host_Read_Clipboard_Buffer", Store::Vocabulary::IPC::Native_Host_Read_Clipboard_Buffer),
	("Native_Host_Read_Clipboard_Find_Text", Store::Vocabulary::IPC::Native_Host_Read_Clipboard_Find_Text),
	("Native_Host_Read_Clipboard_Text", Store::Vocabulary::IPC::Native_Host_Read_Clipboard_Text),
	("Native_Host_Read_Image", Store::Vocabulary::IPC::Native_Host_Read_Image),
	("Native_Host_Relaunch", Store::Vocabulary::IPC::Native_Host_Relaunch),
	("Native_Host_Reload", Store::Vocabulary::IPC::Native_Host_Reload),
	("Native_Host_Resolve_Proxy", Store::Vocabulary::IPC::Native_Host_Resolve_Proxy),
	("Native_Host_Save_Window_Splash", Store::Vocabulary::IPC::Native_Host_Save_Window_Splash),
	("Native_Host_Set_Background_Throttling", Store::Vocabulary::IPC::Native_Host_Set_Background_Throttling),
	("Native_Host_Set_Document_Edited", Store::Vocabulary::IPC::Native_Host_Set_Document_Edited),
	("Native_Host_Set_Minimum_Size", Store::Vocabulary::IPC::Native_Host_Set_Minimum_Size),
	("Native_Host_Set_Represented_Filename", Store::Vocabulary::IPC::Native_Host_Set_Represented_Filename),
	("Native_Host_Set_Title", Store::Vocabulary::IPC::Native_Host_Set_Title),
	("Native_Host_Set_Window_Always_On_Top", Store::Vocabulary::IPC::Native_Host_Set_Window_Always_On_Top),
	("Native_Host_Show_Item_In_Folder", Store::Vocabulary::IPC::Native_Host_Show_Item_In_Folder),
	("Native_Host_Show_Message_Box", Store::Vocabulary::IPC::Native_Host_Show_Message_Box),
	("Native_Host_Show_Next_Window_Tab", Store::Vocabulary::IPC::Native_Host_Show_Next_Window_Tab),
	("Native_Host_Show_Open_Dialog", Store::Vocabulary::IPC::Native_Host_Show_Open_Dialog),
	("Native_Host_Show_Previous_Window_Tab", Store::Vocabulary::IPC::Native_Host_Show_Previous_Window_Tab),
	("Native_Host_Show_Save_Dialog", Store::Vocabulary::IPC::Native_Host_Show_Save_Dialog),
	("Native_Host_Start_Power_Save_Blocker", Store::Vocabulary::IPC::Native_Host_Start_Power_Save_Blocker),
	("Native_Host_Stop_Power_Save_Blocker", Store::Vocabulary::IPC::Native_Host_Stop_Power_Save_Blocker),
	("Native_Host_Toggle_Dev_Tools", Store::Vocabulary::IPC::Native_Host_Toggle_Dev_Tools),
	("Native_Host_Toggle_Full_Screen", Store::Vocabulary::IPC::Native_Host_Toggle_Full_Screen),
	("Native_Host_Toggle_Window_Always_On_Top", Store::Vocabulary::IPC::Native_Host_Toggle_Window_Always_On_Top),
	("Native_Host_Toggle_Window_Tabs_Bar", Store::Vocabulary::IPC::Native_Host_Toggle_Window_Tabs_Bar),
	("Native_Host_Trigger_Paste", Store::Vocabulary::IPC::Native_Host_Trigger_Paste),
	("Native_Host_Uninstall_Shell_Command", Store::Vocabulary::IPC::Native_Host_Uninstall_Shell_Command),
	("Native_Host_Unmaximize_Window", Store::Vocabulary::IPC::Native_Host_Unmaximize_Window),
	("Native_Host_Update_Touch_Bar", Store::Vocabulary::IPC::Native_Host_Update_Touch_Bar),
	("Native_Host_Update_Window_Accent_Color", Store::Vocabulary::IPC::Native_Host_Update_Window_Accent_Color),
	("Native_Host_Update_Window_Controls", Store::Vocabulary::IPC::Native_Host_Update_Window_Controls),
	("Native_Host_Write_Clipboard_Buffer", Store::Vocabulary::IPC::Native_Host_Write_Clipboard_Buffer),
	("Native_Host_Write_Clipboard_Find_Text", Store::Vocabulary::IPC::Native_Host_Write_Clipboard_Find_Text),
	("Native_Host_Write_Clipboard_Text", Store::Vocabulary::IPC::Native_Host_Write_Clipboard_Text),
	("Native_Managed_Settings_Get_Managed_Settings", Store::Vocabulary::IPC::Native_Managed_Settings_Get_Managed_Settings),
	("Native_Managed_Settings_Update_Policy_Definitions", Store::Vocabulary::IPC::Native_Managed_Settings_Update_Policy_Definitions),
	("Notification_End_Progress", Store::Vocabulary::IPC::Notification_End_Progress),
	("Notification_Show", Store::Vocabulary::IPC::Notification_Show),
	("Notification_Show_Progress", Store::Vocabulary::IPC::Notification_Show_Progress),
	("Notification_Update_Progress", Store::Vocabulary::IPC::Notification_Update_Progress),
	("Output_Append", Store::Vocabulary::IPC::Output_Append),
	("Process_Get_Arch", Store::Vocabulary::IPC::Process_Get_Arch),
	("Process_Get_Cpu_Info", Store::Vocabulary::IPC::Process_Get_Cpu_Info),
	("Process_Get_Exec_Path", Store::Vocabulary::IPC::Process_Get_Exec_Path),
	("Process_Get_Memory_Info", Store::Vocabulary::IPC::Process_Get_Memory_Info),
	("Process_Get_Pid", Store::Vocabulary::IPC::Process_Get_Pid),
	("Process_Get_Platform", Store::Vocabulary::IPC::Process_Get_Platform),
	("Progress_Begin", Store::Vocabulary::IPC::Progress_Begin),
	("Progress_End", Store::Vocabulary::IPC::Progress_End),
	("Progress_Report", Store::Vocabulary::IPC::Progress_Report),
	("Quick_Input_Show_Input_Box", Store::Vocabulary::IPC::Quick_Input_Show_Input_Box),
	("Quick_Input_Show_Quick_Pick", Store::Vocabulary::IPC::Quick_Input_Show_Quick_Pick),
	("Scm_Create_Source_Control", Store::Vocabulary::IPC::Scm_Create_Source_Control),
	("Scm_Get_Source_Controls", Store::Vocabulary::IPC::Scm_Get_Source_Controls),
	("Scm_Set_Active_Provider", Store::Vocabulary::IPC::Scm_Set_Active_Provider),
	("Storage_Close", Store::Vocabulary::IPC::Storage_Close),
	("Storage_Delete", Store::Vocabulary::IPC::Storage_Delete),
	("Storage_Get", Store::Vocabulary::IPC::Storage_Get),
	("Storage_Get_Items", Store::Vocabulary::IPC::Storage_Get_Items),
	("Storage_Is_Used", Store::Vocabulary::IPC::Storage_Is_Used),
	("Storage_Keys", Store::Vocabulary::IPC::Storage_Keys),
	("Storage_Log_Storage", Store::Vocabulary::IPC::Storage_Log_Storage),
	("Storage_On_Did_Change_Items", Store::Vocabulary::IPC::Storage_On_Did_Change_Items),
	("Storage_Optimize", Store::Vocabulary::IPC::Storage_Optimize),
	("Storage_Set", Store::Vocabulary::IPC::Storage_Set),
	("Storage_Update_Items", Store::Vocabulary::IPC::Storage_Update_Items),
	("Tasks_Execute_Task", Store::Vocabulary::IPC::Tasks_Execute_Task),
	("Tasks_Get_Task_Execution", Store::Vocabulary::IPC::Tasks_Get_Task_Execution),
	("Tasks_Get_Tasks", Store::Vocabulary::IPC::Tasks_Get_Tasks),
	("Terminal_Create", Store::Vocabulary::IPC::Terminal_Create),
	("Terminal_Dispose", Store::Vocabulary::IPC::Terminal_Dispose),
	("Terminal_Hide", Store::Vocabulary::IPC::Terminal_Hide),
	("Terminal_Layout_Info", Store::Vocabulary::IPC::Terminal_Layout_Info),
	("Terminal_Send_Text", Store::Vocabulary::IPC::Terminal_Send_Text),
	("Terminal_Show", Store::Vocabulary::IPC::Terminal_Show),
	("Text_Open", Store::Vocabulary::IPC::Text_Open),
	("Text_File_Read", Store::Vocabulary::IPC::Text_File_Read),
	("Text_File_Save", Store::Vocabulary::IPC::Text_File_Save),
	("Text_File_Write", Store::Vocabulary::IPC::Text_File_Write),
	("Themes_Get_Color_Theme", Store::Vocabulary::IPC::Themes_Get_Color_Theme),
	("Tree_Collapse_Element", Store::Vocabulary::IPC::Tree_Collapse_Element),
	("Tree_Expand_Element", Store::Vocabulary::IPC::Tree_Expand_Element),
	("Tree_Get_Children", Store::Vocabulary::IPC::Tree_Get_Children),
	("Tree_Reveal", Store::Vocabulary::IPC::Tree_Reveal),
	("Tree_Selection_Changed", Store::Vocabulary::IPC::Tree_Selection_Changed),
	("Tree_Visibility_Changed", Store::Vocabulary::IPC::Tree_Visibility_Changed),
	("Update_Apply_Update", Store::Vocabulary::IPC::Update_Apply_Update),
	("Update_Check_For_Updates", Store::Vocabulary::IPC::Update_Check_For_Updates),
	("Update_Download_Update", Store::Vocabulary::IPC::Update_Download_Update),
	("Update_Is_Latest_Version", Store::Vocabulary::IPC::Update_Is_Latest_Version),
	("Update_Quit_And_Install", Store::Vocabulary::IPC::Update_Quit_And_Install),
	("Url_Open_External", Store::Vocabulary::IPC::Url_Open_External),
	("Url_Register_External_Uri_Opener", Store::Vocabulary::IPC::Url_Register_External_Uri_Opener),
	("Window_Get_Active_Window_Count", Store::Vocabulary::IPC::Window_Get_Active_Window_Count),
	("Window_Reveal_Range", Store::Vocabulary::IPC::Window_Reveal_Range),
	("Window_Set_Title", Store::Vocabulary::IPC::Window_Set_Title),
	("Workbench_Get_Configuration", Store::Vocabulary::IPC::Workbench_Get_Configuration),
	("Working_Copy_Get_All_Dirty", Store::Vocabulary::IPC::Working_Copy_Get_All_Dirty),
	("Working_Copy_Get_Dirty_Count", Store::Vocabulary::IPC::Working_Copy_Get_Dirty_Count),
	("Working_Copy_Is_Dirty", Store::Vocabulary::IPC::Working_Copy_Is_Dirty),
	("Working_Copy_Set_Dirty", Store::Vocabulary::IPC::Working_Copy_Set_Dirty),
	("Workspace_Open_Text_Document", Store::Vocabulary::IPC::Workspace_Open_Text_Document),
	("Workspaces_Add_Folder", Store::Vocabulary::IPC::Workspaces_Add_Folder),
	("Workspaces_Add_Recently_Opened", Store::Vocabulary::IPC::Workspaces_Add_Recently_Opened),
	("Workspaces_Add_Work_Space_Folders", Store::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders),
	("Workspaces_Clear_Recently_Opened", Store::Vocabulary::IPC::Workspaces_Clear_Recently_Opened),
	("Workspaces_Create_Untitled_Workspace", Store::Vocabulary::IPC::Workspaces_Create_Untitled_Workspace),
	("Workspaces_Delete_Untitled_Workspace", Store::Vocabulary::IPC::Workspaces_Delete_Untitled_Workspace),
];

/// Constants whose Rust name differs from the channel variant spelling while
/// naming the same channel wire.
const Aliases:&[(&str, &str)] = &[(
	"Extensions_Reset_Pinned_State_For_All_User_Extensions",
	"ExtensionsResetPinnedState",
)];

/// A name with underscores removed and ASCII lowercased, so
/// `Commands_Execute` and `CommandsExecute` compare equal.
fn Normalize(Name:&str) -> String { Name.replace('_', "").to_ascii_lowercase() }

/// Every vocabulary constant that names a channel holds that channel's wire.
#[test]
fn EveryVocabularyConstantThatNamesAChannelMatchesItsWire() {
	let Channels:Vec<(&str, &str, String)> = Enum::All()
		.iter()
		.map(|Variant| {
			(Variant.Name(), Variant.AsStr(), Normalize(Variant.Name()))
		})
		.collect();

	let mut Shared = 0usize;

	let mut Matched = 0usize;

	for (Name, Value) in Constants {
		let (Name, Value) = (*Name, *Value);

		let Key = Normalize(
			Aliases
				.iter()
				.find_map(|(Alias, Variant)| {
					(*Alias == Name).then_some(*Variant)
				})
				.unwrap_or(Name),
		);

		if let Some((VariantName, Wire, _)) =
			Channels.iter().find(|(_, _, Norm)| *Norm == Key)
		{
			assert_eq!(
				Value, *Wire,
				"Store::Vocabulary::IPC::{Name} = {Value:?} disagrees with \
				 Channel::{VariantName} = {Wire:?}"
			);

			Matched += 1;
		}

		if Value.parse::<Enum>().is_ok() {
			Shared += 1;
		}
	}

	assert_eq!(
		Shared, 405,
		"expected 405 Store::Vocabulary::IPC constants to share a \
		 Channel wire; update this ledger with the registry"
	);

	assert_eq!(
		Matched, Shared,
		"every shared vocabulary wire must name-match a channel variant"
	);
}

/// The vocabulary holds no empty or duplicate wire strings.
#[test]
fn VocabularyConstantsAreUniqueAndNonEmpty() {
	let mut Seen:BTreeSet<&str> = BTreeSet::new();

	for (Name, Value) in Constants {
		assert!(!Value.is_empty(), "Store::Vocabulary::IPC::{Name} is empty");

		assert!(
			Seen.insert(*Value),
			"duplicate Store::Vocabulary::IPC value {Value:?} at {Name}"
		);
	}

	assert_eq!(Seen.len(), Constants.len());
}
