//! # Common::Test::IPCVocabulary::Constants: every Store::Foundation::Contracts::Vocabulary::IPC constant
//!
//! Every `Store::Foundation::Contracts::Vocabulary::IPC` constant, as `(name, value)`.

pub(crate) const Const:&[(&str, &str)] = &[
	("Mountain_Invoke", Store::Foundation::Contracts::Vocabulary::IPC::Mountain::Invoke::Const),

	("Diagnostic_Log", Store::Foundation::Contracts::Vocabulary::IPC::Diagnostic::Log::Const),

	("Lifecycle_Advance_Phase", Store::Foundation::Contracts::Vocabulary::IPC::Lifecycle::Advance_Phase::Const),

	("Extensions_Set_Disabled", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Set_Disabled::Const),

	("Lifecycle_Get_Phase", Store::Foundation::Contracts::Vocabulary::IPC::Lifecycle::Get_Phase::Const),

	("Lifecycle_When_Phase", Store::Foundation::Contracts::Vocabulary::IPC::Lifecycle::When_Phase::Const),

	("Lifecycle_Set_Phase", Store::Foundation::Contracts::Vocabulary::IPC::Lifecycle::Set_Phase::Const),

	("Lifecycle_Request_Shutdown", Store::Foundation::Contracts::Vocabulary::IPC::Lifecycle::Request_Shutdown::Const),

	("Extensions_Activate", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Activate::Const),

	("Extensions_Download", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Download::Const),

	("Extensions_Get", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get::Const),

	("Extensions_Get_All", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_All::Const),

	("Extensions_Get_Core_Translation", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Core_Translation::Const),

	("Extensions_Get_Extensions", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Extensions::Const),

	("Extensions_Get_Extensions_Control_Manifest", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Extensions_Control_Manifest::Const),

	("Extensions_Get_Installed", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Installed::Const),

	("Extensions_Get_Manifest", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Manifest::Const),

	("Extensions_Get_Recommendations", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Recommendations::Const),

	("Extensions_Get_Uninstalled", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Get_Uninstalled::Const),

	("Extensions_Install", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Install::Const),

	("Extensions_Is_Active", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Is_Active::Const),

	("Extensions_Query", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Query::Const),

	("Extensions_Reinstall", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Reinstall::Const),

	("Extensions_Reset_Pinned_State_For_All_User_Extensions", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Reset_Pinned_State_For_All_User_Extensions::Const),

	("Extensions_Scan_System_Extensions", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Scan_System_Extensions::Const),

	("Extensions_Scan_User_Extensions", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Scan_User_Extensions::Const),

	("Extensions_Search", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Search::Const),

	("Extensions_Uninstall", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Uninstall::Const),

	("Extensions_Update_Metadata", Store::Foundation::Contracts::Vocabulary::IPC::Extensions::Update_Metadata::Const),

	("Git_Cancel", Store::Foundation::Contracts::Vocabulary::IPC::Git::Cancel::Const),

	("Git_Checkout", Store::Foundation::Contracts::Vocabulary::IPC::Git::Checkout::Const),

	("Git_Clone", Store::Foundation::Contracts::Vocabulary::IPC::Git::Clone::Const),

	("Git_Exec", Store::Foundation::Contracts::Vocabulary::IPC::Git::Exec::Const),

	("Git_Fetch", Store::Foundation::Contracts::Vocabulary::IPC::Git::Fetch::Const),

	("Git_Is_Available", Store::Foundation::Contracts::Vocabulary::IPC::Git::Is_Available::Const),

	("Git_Pull", Store::Foundation::Contracts::Vocabulary::IPC::Git::Pull::Const),

	("Git_Push", Store::Foundation::Contracts::Vocabulary::IPC::Git::Push::Const),

	("Git_Rev_List_Count", Store::Foundation::Contracts::Vocabulary::IPC::Git::Rev_List_Count::Const),

	("Git_Rev_Parse", Store::Foundation::Contracts::Vocabulary::IPC::Git::Rev_Parse::Const),

	("History_Can_Go_Back", Store::Foundation::Contracts::Vocabulary::IPC::History::Can_Go_Back::Const),

	("History_Can_Go_Forward", Store::Foundation::Contracts::Vocabulary::IPC::History::Can_Go_Forward::Const),

	("History_Clear", Store::Foundation::Contracts::Vocabulary::IPC::History::Clear::Const),

	("History_Get_Stack", Store::Foundation::Contracts::Vocabulary::IPC::History::Get_Stack::Const),

	("History_Go_Back", Store::Foundation::Contracts::Vocabulary::IPC::History::Go_Back::Const),

	("History_Go_Forward", Store::Foundation::Contracts::Vocabulary::IPC::History::Go_Forward::Const),

	("History_Push", Store::Foundation::Contracts::Vocabulary::IPC::History::Push::Const),

	("Label_Get_Base", Store::Foundation::Contracts::Vocabulary::IPC::Label::Get_Base::Const),

	("Label_Get_URI", Store::Foundation::Contracts::Vocabulary::IPC::Label::Get_URI::Const),

	("Label_Get_Workspace", Store::Foundation::Contracts::Vocabulary::IPC::Label::Get_Workspace::Const),

	("Output_Append_Line", Store::Foundation::Contracts::Vocabulary::IPC::Output::Append_Line::Const),

	("Output_Clear", Store::Foundation::Contracts::Vocabulary::IPC::Output::Clear::Const),

	("Output_Create", Store::Foundation::Contracts::Vocabulary::IPC::Output::Create::Const),

	("Output_Dispose", Store::Foundation::Contracts::Vocabulary::IPC::Output::Dispose::Const),

	("Output_Replace", Store::Foundation::Contracts::Vocabulary::IPC::Output::Replace::Const),

	("Output_Show", Store::Foundation::Contracts::Vocabulary::IPC::Output::Show::Const),

	("Search_Cancel", Store::Foundation::Contracts::Vocabulary::IPC::Search::Cancel::Const),

	("Search_Clear_Cache", Store::Foundation::Contracts::Vocabulary::IPC::Search::Clear_Cache::Const),

	("Search_File_Search", Store::Foundation::Contracts::Vocabulary::IPC::Search::File_Search::Const),

	("Search_Find_Files", Store::Foundation::Contracts::Vocabulary::IPC::Search::Find_Files::Const),

	("Search_Find_In_Files", Store::Foundation::Contracts::Vocabulary::IPC::Search::Find_In_Files::Const),

	("Search_On_Did_Change_Result", Store::Foundation::Contracts::Vocabulary::IPC::Search::On_Did_Change_Result::Const),

	("Search_Search_File", Store::Foundation::Contracts::Vocabulary::IPC::Search::Search_File::Const),

	("Search_Search_Text", Store::Foundation::Contracts::Vocabulary::IPC::Search::Search_Text::Const),

	("Search_Text_Search", Store::Foundation::Contracts::Vocabulary::IPC::Search::Text_Search::Const),

	("Themes_Get_Active", Store::Foundation::Contracts::Vocabulary::IPC::Themes::Get_Active::Const),

	("Themes_List", Store::Foundation::Contracts::Vocabulary::IPC::Themes::List::Const),

	("Themes_Set", Store::Foundation::Contracts::Vocabulary::IPC::Themes::Set::Const),

	("Workspaces_Enter_Workspace", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Enter_Workspace::Const),

	("Workspaces_Get_Dirty_Workspaces", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Dirty_Workspaces::Const),

	("Workspaces_Get_Folders", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Folders::Const),

	("Workspaces_Get_Name", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Name::Const),

	("Workspaces_Get_Recently_Opened", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Recently_Opened::Const),

	("Workspaces_Get_Work_Space_Name", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Work_Space_Name::Const),

	("Workspaces_Get_Workspace", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Workspace::Const),

	("Workspaces_Get_Workspace_Folders", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Workspace_Folders::Const),

	("Workspaces_Get_Workspace_Identifier", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Get_Workspace_Identifier::Const),

	("Workspaces_On_Did_Change_Workspace_Folders", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::On_Did_Change_Workspace_Folders::Const),

	("Workspaces_On_Did_Change_Workspace_Name", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::On_Did_Change_Workspace_Name::Const),

	("Workspaces_Remove_Folder", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Remove_Folder::Const),

	("Workspaces_Remove_Recently_Opened", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Remove_Recently_Opened::Const),

	("Workspaces_Remove_Work_Space_Folders", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Remove_Work_Space_Folders::Const),

	("Auth_Create_Session", Store::Foundation::Contracts::Vocabulary::IPC::Auth::Create_Session::Const),

	("Auth_Get_Sessions", Store::Foundation::Contracts::Vocabulary::IPC::Auth::Get_Sessions::Const),

	("Auth_Remove_Session", Store::Foundation::Contracts::Vocabulary::IPC::Auth::Remove_Session::Const),

	("Auth_Validate_Token", Store::Foundation::Contracts::Vocabulary::IPC::Auth::Validate_Token::Const),

	("Browser_View_Close_Dev_Tools", Store::Foundation::Contracts::Vocabulary::IPC::Browser_View::Close_Dev_Tools::Const),

	("Browser_View_Get_Browser_Views", Store::Foundation::Contracts::Vocabulary::IPC::Browser_View::Get_Browser_Views::Const),

	("Browser_View_Open_Dev_Tools", Store::Foundation::Contracts::Vocabulary::IPC::Browser_View::Open_Dev_Tools::Const),

	("Browser_View_Update_Configuration", Store::Foundation::Contracts::Vocabulary::IPC::Browser_View::Update_Configuration::Const),

	("Browser_View_Update_Keybindings", Store::Foundation::Contracts::Vocabulary::IPC::Browser_View::Update_Keybindings::Const),

	("Browser_View_Update_Theme", Store::Foundation::Contracts::Vocabulary::IPC::Browser_View::Update_Theme::Const),

	("Cocoon_Extension_Host_Message", Store::Foundation::Contracts::Vocabulary::IPC::Cocoon::Extension_Host_Message::Const),

	("Commands_Execute", Store::Foundation::Contracts::Vocabulary::IPC::Commands::Execute::Const),

	("Commands_Execute_Command", Store::Foundation::Contracts::Vocabulary::IPC::Commands::Execute_Command::Const),

	("Commands_Get_All", Store::Foundation::Contracts::Vocabulary::IPC::Commands::Get_All::Const),

	("Commands_Get_Commands", Store::Foundation::Contracts::Vocabulary::IPC::Commands::Get_Commands::Const),

	("Commands_On_Did_Execute_Command", Store::Foundation::Contracts::Vocabulary::IPC::Commands::On_Did_Execute_Command::Const),

	("Commands_On_Did_Register_Command", Store::Foundation::Contracts::Vocabulary::IPC::Commands::On_Did_Register_Command::Const),

	("Commands_Register_Command", Store::Foundation::Contracts::Vocabulary::IPC::Commands::Register_Command::Const),

	("Commands_Unregister_Command", Store::Foundation::Contracts::Vocabulary::IPC::Commands::Unregister_Command::Const),

	("Configuration_Get", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::Get::Const),

	("Configuration_Get_Value", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::Get_Value::Const),

	("Configuration_Inspect", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::Inspect::Const),

	("Configuration_Lookup", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::Lookup::Const),

	("Configuration_On_Did_Change", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::On_Did_Change::Const),

	("Configuration_Update", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::Update::Const),

	("Configuration_Update_Value", Store::Foundation::Contracts::Vocabulary::IPC::Configuration::Update_Value::Const),

	("Debug_Add_Breakpoints", Store::Foundation::Contracts::Vocabulary::IPC::Debug::Add_Breakpoints::Const),

	("Debug_As_Debug_Source_URI", Store::Foundation::Contracts::Vocabulary::IPC::Debug::As_Debug_Source_URI::Const),

	("Debug_Get_Breakpoints", Store::Foundation::Contracts::Vocabulary::IPC::Debug::Get_Breakpoints::Const),

	("Debug_Get_Sessions", Store::Foundation::Contracts::Vocabulary::IPC::Debug::Get_Sessions::Const),

	("Debug_Remove_Breakpoints", Store::Foundation::Contracts::Vocabulary::IPC::Debug::Remove_Breakpoints::Const),

	("Debug_Start_Debugging", Store::Foundation::Contracts::Vocabulary::IPC::Debug::Start_Debugging::Const),

	("Debug_Stop_Debugging", Store::Foundation::Contracts::Vocabulary::IPC::Debug::Stop_Debugging::Const),

	("Decorations_Clear", Store::Foundation::Contracts::Vocabulary::IPC::Decorations::Clear::Const),

	("Decorations_Get", Store::Foundation::Contracts::Vocabulary::IPC::Decorations::Get::Const),

	("Decorations_Get_Many", Store::Foundation::Contracts::Vocabulary::IPC::Decorations::Get_Many::Const),

	("Decorations_Set", Store::Foundation::Contracts::Vocabulary::IPC::Decorations::Set::Const),

	("Diagnostic_Get_Boot_Marks", Store::Foundation::Contracts::Vocabulary::IPC::Diagnostic::Get_Boot_Marks::Const),

	("Editor_Reveal_Range", Store::Foundation::Contracts::Vocabulary::IPC::Editor::Reveal_Range::Const),

	("Encryption_Decrypt", Store::Foundation::Contracts::Vocabulary::IPC::Encryption::Decrypt::Const),

	("Encryption_Encrypt", Store::Foundation::Contracts::Vocabulary::IPC::Encryption::Encrypt::Const),

	("Env_As_External_URI", Store::Foundation::Contracts::Vocabulary::IPC::Env::As_External_URI::Const),

	("Env_Resolve_External_URI", Store::Foundation::Contracts::Vocabulary::IPC::Env::Resolve_External_URI::Const),

	("Environment_Get", Store::Foundation::Contracts::Vocabulary::IPC::Environment::Get::Const),

	("Extension_Host_Starter_Create_Extension_Host", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Starter::Create_Extension_Host::Const),

	("Extension_Host_Starter_Get_Exit_Info", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Starter::Get_Exit_Info::Const),

	("Extension_Host_Starter_Kill", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Starter::Kill::Const),

	("Extension_Host_Starter_Start", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Starter::Start::Const),

	("Extension_Host_Starter_Wait_For_Exit", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Starter::Wait_For_Exit::Const),

	("Extensionhostdebugservice_Attach_Session", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Debug_Service::Attach_Session::Const),

	("Extensionhostdebugservice_Close", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Debug_Service::Close::Const),

	("Extensionhostdebugservice_Reload", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Debug_Service::Reload::Const),

	("Extensionhostdebugservice_Terminate_Session", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Host_Debug_Service::Terminate_Session::Const),

	("Extension_Lock_Acquire", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Lock::Acquire::Const),

	("Extension_Lock_Release", Store::Foundation::Contracts::Vocabulary::IPC::Extension_Lock::Release::Const),

	("File_Clone_File", Store::Foundation::Contracts::Vocabulary::IPC::File::Clone_File::Const),

	("File_Close", Store::Foundation::Contracts::Vocabulary::IPC::File::Close::Const),

	("File_Copy", Store::Foundation::Contracts::Vocabulary::IPC::File::Copy::Const),

	("File_Delete", Store::Foundation::Contracts::Vocabulary::IPC::File::Delete::Const),

	("File_Exists", Store::Foundation::Contracts::Vocabulary::IPC::File::Exists::Const),

	("File_Mkdir", Store::Foundation::Contracts::Vocabulary::IPC::File::Mkdir::Const),

	("File_Move", Store::Foundation::Contracts::Vocabulary::IPC::File::Move::Const),

	("File_Open", Store::Foundation::Contracts::Vocabulary::IPC::File::Open::Const),

	("File_Read", Store::Foundation::Contracts::Vocabulary::IPC::File::Read::Const),

	("File_Read_Binary", Store::Foundation::Contracts::Vocabulary::IPC::File::Read_Binary::Const),

	("File_Read_File", Store::Foundation::Contracts::Vocabulary::IPC::File::Read_File::Const),

	("File_Readdir", Store::Foundation::Contracts::Vocabulary::IPC::File::Readdir::Const),

	("File_Realpath", Store::Foundation::Contracts::Vocabulary::IPC::File::Realpath::Const),

	("File_Rename", Store::Foundation::Contracts::Vocabulary::IPC::File::Rename::Const),

	("File_Stat", Store::Foundation::Contracts::Vocabulary::IPC::File::Stat::Const),

	("File_Unwatch", Store::Foundation::Contracts::Vocabulary::IPC::File::Unwatch::Const),

	("File_Watch", Store::Foundation::Contracts::Vocabulary::IPC::File::Watch::Const),

	("File_Write", Store::Foundation::Contracts::Vocabulary::IPC::File::Write::Const),

	("File_Write_Binary", Store::Foundation::Contracts::Vocabulary::IPC::File::Write_Binary::Const),

	("File_Write_File", Store::Foundation::Contracts::Vocabulary::IPC::File::Write_File::Const),

	("File_Managed_Settings_Get_Managed_Settings", Store::Foundation::Contracts::Vocabulary::IPC::File_Managed_Settings::Get_Managed_Settings::Const),

	("File_Managed_Settings_Get_Raw_Managed_Settings", Store::Foundation::Contracts::Vocabulary::IPC::File_Managed_Settings::Get_Raw_Managed_Settings::Const),

	("Keybinding_Add", Store::Foundation::Contracts::Vocabulary::IPC::Keybinding::Add::Const),

	("Keybinding_Evaluate_When", Store::Foundation::Contracts::Vocabulary::IPC::Keybinding::Evaluate_When::Const),

	("Keybinding_Get_All", Store::Foundation::Contracts::Vocabulary::IPC::Keybinding::Get_All::Const),

	("Keybinding_Lookup", Store::Foundation::Contracts::Vocabulary::IPC::Keybinding::Lookup::Const),

	("Keybinding_Remove", Store::Foundation::Contracts::Vocabulary::IPC::Keybinding::Remove::Const),

	("Keybinding_Resolve", Store::Foundation::Contracts::Vocabulary::IPC::Keybinding::Resolve::Const),

	("Language_Cancel_Request", Store::Foundation::Contracts::Vocabulary::IPC::Language::Cancel_Request::Const),

	("Language_Get_Languages", Store::Foundation::Contracts::Vocabulary::IPC::Language::Get_Languages::Const),

	("Language_Prepare_Call_Hierarchy", Store::Foundation::Contracts::Vocabulary::IPC::Language::Prepare_Call_Hierarchy::Const),

	("Language_Prepare_Type_Hierarchy", Store::Foundation::Contracts::Vocabulary::IPC::Language::Prepare_Type_Hierarchy::Const),

	("Language_Provide_Call_Hierarchy_Incoming_Calls", Store::Foundation::Contracts::Vocabulary::IPC::Language::Provide_Call_Hierarchy_Incoming_Calls::Const),

	("Language_Provide_Call_Hierarchy_Outgoing_Calls", Store::Foundation::Contracts::Vocabulary::IPC::Language::Provide_Call_Hierarchy_Outgoing_Calls::Const),

	("Language_Provide_Inline_Completions", Store::Foundation::Contracts::Vocabulary::IPC::Language::Provide_Inline_Completions::Const),

	("Language_Provide_Linked_Editing_Ranges", Store::Foundation::Contracts::Vocabulary::IPC::Language::Provide_Linked_Editing_Ranges::Const),

	("Language_Provide_Type_Hierarchy_Subtypes", Store::Foundation::Contracts::Vocabulary::IPC::Language::Provide_Type_Hierarchy_Subtypes::Const),

	("Language_Provide_Type_Hierarchy_Supertypes", Store::Foundation::Contracts::Vocabulary::IPC::Language::Provide_Type_Hierarchy_Supertypes::Const),

	("Languages_Get_All", Store::Foundation::Contracts::Vocabulary::IPC::Languages::Get_All::Const),

	("Languages_Get_Encoded_Language_ID", Store::Foundation::Contracts::Vocabulary::IPC::Languages::Get_Encoded_Language_ID::Const),

	("Languages_Get_Languages", Store::Foundation::Contracts::Vocabulary::IPC::Languages::Get_Languages::Const),

	("Local_PTY_Accept_Detach_Instance_Reply", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const),

	("Local_PTY_Acknowledge_Data_Event", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Acknowledge_Data_Event::Const),

	("Local_PTY_Attach_To_Process", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Attach_To_Process::Const),

	("Local_PTY_Clear_Buffer", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Clear_Buffer::Const),

	("Local_PTY_Create_Process", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Create_Process::Const),

	("Local_PTY_Detach_From_Process", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Detach_From_Process::Const),

	("Local_PTY_Dispose", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Dispose::Const),

	("Local_PTY_Free_Port_Kill_Process", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Free_Port_Kill_Process::Const),

	("Local_PTY_Get_Backend_OS", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Backend_OS::Const),

	("Local_PTY_Get_CWD", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_CWD::Const),

	("Local_PTY_Get_Default_System_Shell", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Default_System_Shell::Const),

	("Local_PTY_Get_Environment", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Environment::Const),

	("Local_PTY_Get_Initial_CWD", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Initial_CWD::Const),

	("Local_PTY_Get_Latency", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Latency::Const),

	("Local_PTY_Get_Performance_Marks", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Performance_Marks::Const),

	("Local_PTY_Get_Profiles", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Profiles::Const),

	("Local_PTY_Get_Revived_PTY_New_ID", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const),

	("Local_PTY_Get_Terminal_Layout_Info", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_Terminal_Layout_Info::Const),

	("Local_PTY_Get_WSL_Path", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Get_WSL_Path::Const),

	("Local_PTY_Input", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Input::Const),

	("Local_PTY_Install_Auto_Reply", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Install_Auto_Reply::Const),

	("Local_PTY_List_Processes", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::List_Processes::Const),

	("Local_PTY_Orphan_Question_Reply", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Orphan_Question_Reply::Const),

	("Local_PTY_Process_Binary", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Process_Binary::Const),

	("Local_PTY_Reduce_Connection_Grace_Time", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Reduce_Connection_Grace_Time::Const),

	("Local_PTY_Refresh_Property", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Refresh_Property::Const),

	("Local_PTY_Request_Detach_Instance", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Request_Detach_Instance::Const),

	("Local_PTY_Resize", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Resize::Const),

	("Local_PTY_Revive_Terminal_Processes", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Revive_Terminal_Processes::Const),

	("Local_PTY_Send_Signal", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Send_Signal::Const),

	("Local_PTY_Serialize_Terminal_State", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Serialize_Terminal_State::Const),

	("Local_PTY_Set_Active", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Active::Const),

	("Local_PTY_Set_CWD", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_CWD::Const),

	("Local_PTY_Set_Interacted", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Interacted::Const),

	("Local_PTY_Set_Next_Command_ID", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Next_Command_ID::Const),

	("Local_PTY_Set_Parent_Window", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Parent_Window::Const),

	("Local_PTY_Set_Shell_Integration_Active", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Shell_Integration_Active::Const),

	("Local_PTY_Set_Terminal_Layout_Info", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Terminal_Layout_Info::Const),

	("Local_PTY_Set_Unicode_Version", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Set_Unicode_Version::Const),

	("Local_PTY_Shell_Execution_End", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Shell_Execution_End::Const),

	("Local_PTY_Shell_Execution_Start", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Shell_Execution_Start::Const),

	("Local_PTY_Shutdown", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Shutdown::Const),

	("Local_PTY_Shutdown_All", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Shutdown_All::Const),

	("Local_PTY_Spawn", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Spawn::Const),

	("Local_PTY_Start", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Start::Const),

	("Local_PTY_Uninstall_All_Auto_Replies", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Uninstall_All_Auto_Replies::Const),

	("Local_PTY_Update_Icon", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Update_Icon::Const),

	("Local_PTY_Update_Property", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Update_Property::Const),

	("Local_PTY_Update_Title", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Update_Title::Const),

	("Local_PTY_Write", Store::Foundation::Contracts::Vocabulary::IPC::Local_PTY::Write::Const),

	("Log_Create_Logger", Store::Foundation::Contracts::Vocabulary::IPC::Log::Create_Logger::Const),

	("Log_Register_Logger", Store::Foundation::Contracts::Vocabulary::IPC::Log::Register_Logger::Const),

	("Logger_Create_Logger", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Create_Logger::Const),

	("Logger_Critical", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Critical::Const),

	("Logger_Debug", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Debug::Const),

	("Logger_Deregister_Logger", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Deregister_Logger::Const),

	("Logger_Error", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Error::Const),

	("Logger_Flush", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Flush::Const),

	("Logger_Get_Level", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Get_Level::Const),

	("Logger_Get_Registered_Loggers", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Get_Registered_Loggers::Const),

	("Logger_Info", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Info::Const),

	("Logger_Log", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Log::Const),

	("Logger_Register_Logger", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Register_Logger::Const),

	("Logger_Set_Level", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Set_Level::Const),

	("Logger_Set_Visibility", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Set_Visibility::Const),

	("Logger_Trace", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Trace::Const),

	("Logger_Warn", Store::Foundation::Contracts::Vocabulary::IPC::Logger::Warn::Const),

	("Menubar_Update_Menubar", Store::Foundation::Contracts::Vocabulary::IPC::Menubar::Update_Menubar::Const),

	("Model_Close", Store::Foundation::Contracts::Vocabulary::IPC::Model::Close::Const),

	("Model_Get", Store::Foundation::Contracts::Vocabulary::IPC::Model::Get::Const),

	("Model_Get_All", Store::Foundation::Contracts::Vocabulary::IPC::Model::Get_All::Const),

	("Model_Open", Store::Foundation::Contracts::Vocabulary::IPC::Model::Open::Const),

	("Model_Revert", Store::Foundation::Contracts::Vocabulary::IPC::Model::Revert::Const),

	("Model_Set_Encoding", Store::Foundation::Contracts::Vocabulary::IPC::Model::Set_Encoding::Const),

	("Model_Set_Readonly", Store::Foundation::Contracts::Vocabulary::IPC::Model::Set_Readonly::Const),

	("Model_Update_Content", Store::Foundation::Contracts::Vocabulary::IPC::Model::Update_Content::Const),

	("Native_Open_External", Store::Foundation::Contracts::Vocabulary::IPC::Native::Open_External::Const),

	("Native_Show_Item_In_Folder", Store::Foundation::Contracts::Vocabulary::IPC::Native::Show_Item_In_Folder::Const),

	("Native_Host_Close_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Close_Window::Const),

	("Native_Host_Exit", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Exit::Const),

	("Native_Host_Find_Free_Port", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Find_Free_Port::Const),

	("Native_Host_Focus_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Focus_Window::Const),

	("Native_Host_Get_Active_Window_ID", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Active_Window_ID::Const),

	("Native_Host_Get_Current_Thermal_State", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Current_Thermal_State::Const),

	("Native_Host_Get_Cursor_Screen_Point", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Cursor_Screen_Point::Const),

	("Native_Host_Get_Environment_Paths", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Environment_Paths::Const),

	("Native_Host_Get_OS_Color_Scheme", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_OS_Color_Scheme::Const),

	("Native_Host_Get_OS_Properties", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_OS_Properties::Const),

	("Native_Host_Get_OS_Statistics", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_OS_Statistics::Const),

	("Native_Host_Get_OS_Virtual_Machine_Hint", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_OS_Virtual_Machine_Hint::Const),

	("Native_Host_Get_Process_ID", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Process_ID::Const),

	("Native_Host_Get_System_Idle_State", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_System_Idle_State::Const),

	("Native_Host_Get_System_Idle_Time", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_System_Idle_Time::Const),

	("Native_Host_Get_Web_Socket_Config", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Web_Socket_Config::Const),

	("Native_Host_Get_Window_Count", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Window_Count::Const),

	("Native_Host_Get_Windows", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Get_Windows::Const),

	("Native_Host_Has_Clipboard", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Has_Clipboard::Const),

	("Native_Host_Has_WSL_Feature_Installed", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Has_WSL_Feature_Installed::Const),

	("Native_Host_Install_Shell_Command", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Install_Shell_Command::Const),

	("Native_Host_Is_Admin", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Admin::Const),

	("Native_Host_Is_Full_Screen", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Full_Screen::Const),

	("Native_Host_Is_Maximized", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Maximized::Const),

	("Native_Host_Is_On_Battery_Power", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_On_Battery_Power::Const),

	("Native_Host_Is_Port_Free", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Port_Free::Const),

	("Native_Host_Is_Power_Save_Blocker_Started", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Power_Save_Blocker_Started::Const),

	("Native_Host_Is_Running_Under_ARM64_Translation", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Running_Under_ARM64_Translation::Const),

	("Native_Host_Is_Window_Always_On_Top", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Is_Window_Always_On_Top::Const),

	("Native_Host_Kill_Process", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Kill_Process::Const),

	("Native_Host_Load_Certificates", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Load_Certificates::Const),

	("Native_Host_Lookup_Authorization", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Lookup_Authorization::Const),

	("Native_Host_Lookup_Kerberos_Authorization", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Lookup_Kerberos_Authorization::Const),

	("Native_Host_Maximize_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Maximize_Window::Const),

	("Native_Host_Merge_All_Window_Tabs", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Merge_All_Window_Tabs::Const),

	("Native_Host_Minimize_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Minimize_Window::Const),

	("Native_Host_Move_Item_To_Trash", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Move_Item_To_Trash::Const),

	("Native_Host_Move_Window_Tab_To_New_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Move_Window_Tab_To_New_Window::Const),

	("Native_Host_Move_Window_Top", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Move_Window_Top::Const),

	("Native_Host_New_Window_Tab", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::New_Window_Tab::Const),

	("Native_Host_Notify_Ready", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Notify_Ready::Const),

	("Native_Host_On_Did_Change_Maximize_State", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::On_Did_Change_Maximize_State::Const),

	("Native_Host_Open_Agents_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Open_Agents_Window::Const),

	("Native_Host_Open_Auxiliary_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Open_Auxiliary_Window::Const),

	("Native_Host_Open_Dev_Tools", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Open_Dev_Tools::Const),

	("Native_Host_Open_Dev_Tools_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Open_Dev_Tools_Window::Const),

	("Native_Host_Open_External", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Open_External::Const),

	("Native_Host_Pick_File_And_Open", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Pick_File_And_Open::Const),

	("Native_Host_Pick_File_Folder_And_Open", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Pick_File_Folder_And_Open::Const),

	("Native_Host_Pick_Folder_And_Open", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Pick_Folder_And_Open::Const),

	("Native_Host_Pick_Workspace_And_Open", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Pick_Workspace_And_Open::Const),

	("Native_Host_Position_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Position_Window::Const),

	("Native_Host_Quit", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Quit::Const),

	("Native_Host_Read_Clipboard_Buffer", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Read_Clipboard_Buffer::Const),

	("Native_Host_Read_Clipboard_Find_Text", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Read_Clipboard_Find_Text::Const),

	("Native_Host_Read_Clipboard_Text", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Read_Clipboard_Text::Const),

	("Native_Host_Read_Image", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Read_Image::Const),

	("Native_Host_Relaunch", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Relaunch::Const),

	("Native_Host_Reload", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Reload::Const),

	("Native_Host_Resolve_Proxy", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Resolve_Proxy::Const),

	("Native_Host_Save_Window_Splash", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Save_Window_Splash::Const),

	("Native_Host_Set_Background_Throttling", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Set_Background_Throttling::Const),

	("Native_Host_Set_Document_Edited", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Set_Document_Edited::Const),

	("Native_Host_Set_Minimum_Size", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Set_Minimum_Size::Const),

	("Native_Host_Set_Represented_Filename", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Set_Represented_Filename::Const),

	("Native_Host_Set_Title", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Set_Title::Const),

	("Native_Host_Set_Window_Always_On_Top", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Set_Window_Always_On_Top::Const),

	("Native_Host_Show_Item_In_Folder", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Show_Item_In_Folder::Const),

	("Native_Host_Show_Message_Box", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Show_Message_Box::Const),

	("Native_Host_Show_Next_Window_Tab", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Show_Next_Window_Tab::Const),

	("Native_Host_Show_Open_Dialog", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Show_Open_Dialog::Const),

	("Native_Host_Show_Previous_Window_Tab", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Show_Previous_Window_Tab::Const),

	("Native_Host_Show_Save_Dialog", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Show_Save_Dialog::Const),

	("Native_Host_Start_Power_Save_Blocker", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Start_Power_Save_Blocker::Const),

	("Native_Host_Stop_Power_Save_Blocker", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Stop_Power_Save_Blocker::Const),

	("Native_Host_Toggle_Dev_Tools", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Toggle_Dev_Tools::Const),

	("Native_Host_Toggle_Full_Screen", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Toggle_Full_Screen::Const),

	("Native_Host_Toggle_Window_Always_On_Top", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Toggle_Window_Always_On_Top::Const),

	("Native_Host_Toggle_Window_Tabs_Bar", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Toggle_Window_Tabs_Bar::Const),

	("Native_Host_Trigger_Paste", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Trigger_Paste::Const),

	("Native_Host_Uninstall_Shell_Command", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Uninstall_Shell_Command::Const),

	("Native_Host_Unmaximize_Window", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Unmaximize_Window::Const),

	("Native_Host_Update_Touch_Bar", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Update_Touch_Bar::Const),

	("Native_Host_Update_Window_Accent_Color", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Update_Window_Accent_Color::Const),

	("Native_Host_Update_Window_Controls", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Update_Window_Controls::Const),

	("Native_Host_Write_Clipboard_Buffer", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Write_Clipboard_Buffer::Const),

	("Native_Host_Write_Clipboard_Find_Text", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Write_Clipboard_Find_Text::Const),

	("Native_Host_Write_Clipboard_Text", Store::Foundation::Contracts::Vocabulary::IPC::Native_Host::Write_Clipboard_Text::Const),

	("Native_Managed_Settings_Get_Managed_Settings", Store::Foundation::Contracts::Vocabulary::IPC::Native_Managed_Settings::Get_Managed_Settings::Const),

	("Native_Managed_Settings_Update_Policy_Definitions", Store::Foundation::Contracts::Vocabulary::IPC::Native_Managed_Settings::Update_Policy_Definitions::Const),

	("Notification_End_Progress", Store::Foundation::Contracts::Vocabulary::IPC::Notification::End_Progress::Const),

	("Notification_Show", Store::Foundation::Contracts::Vocabulary::IPC::Notification::Show::Const),

	("Notification_Show_Progress", Store::Foundation::Contracts::Vocabulary::IPC::Notification::Show_Progress::Const),

	("Notification_Update_Progress", Store::Foundation::Contracts::Vocabulary::IPC::Notification::Update_Progress::Const),

	("Output_Append", Store::Foundation::Contracts::Vocabulary::IPC::Output::Append::Const),

	("Process_Get_Arch", Store::Foundation::Contracts::Vocabulary::IPC::Process::Get_Arch::Const),

	("Process_Get_CPU_Info", Store::Foundation::Contracts::Vocabulary::IPC::Process::Get_CPU_Info::Const),

	("Process_Get_Exec_Path", Store::Foundation::Contracts::Vocabulary::IPC::Process::Get_Exec_Path::Const),

	("Process_Get_Memory_Info", Store::Foundation::Contracts::Vocabulary::IPC::Process::Get_Memory_Info::Const),

	("Process_Get_PID", Store::Foundation::Contracts::Vocabulary::IPC::Process::Get_PID::Const),

	("Process_Get_Platform", Store::Foundation::Contracts::Vocabulary::IPC::Process::Get_Platform::Const),

	("Progress_Begin", Store::Foundation::Contracts::Vocabulary::IPC::Progress::Begin::Const),

	("Progress_End", Store::Foundation::Contracts::Vocabulary::IPC::Progress::End::Const),

	("Progress_Report", Store::Foundation::Contracts::Vocabulary::IPC::Progress::Report::Const),

	("Quick_Input_Show_Input_Box", Store::Foundation::Contracts::Vocabulary::IPC::Quick_Input::Show_Input_Box::Const),

	("Quick_Input_Show_Quick_Pick", Store::Foundation::Contracts::Vocabulary::IPC::Quick_Input::Show_Quick_Pick::Const),

	("SCM_Create_Source_Control", Store::Foundation::Contracts::Vocabulary::IPC::SCM::Create_Source_Control::Const),

	("SCM_Get_Source_Controls", Store::Foundation::Contracts::Vocabulary::IPC::SCM::Get_Source_Controls::Const),

	("SCM_Set_Active_Provider", Store::Foundation::Contracts::Vocabulary::IPC::SCM::Set_Active_Provider::Const),

	("Storage_Close", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Close::Const),

	("Storage_Delete", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Delete::Const),

	("Storage_Get", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Get::Const),

	("Storage_Get_Items", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Get_Items::Const),

	("Storage_Is_Used", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Is_Used::Const),

	("Storage_Keys", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Keys::Const),

	("Storage_Log_Storage", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Log_Storage::Const),

	("Storage_On_Did_Change_Items", Store::Foundation::Contracts::Vocabulary::IPC::Storage::On_Did_Change_Items::Const),

	("Storage_Optimize", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Optimize::Const),

	("Storage_Set", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Set::Const),

	("Storage_Update_Items", Store::Foundation::Contracts::Vocabulary::IPC::Storage::Update_Items::Const),

	("Tasks_Execute_Task", Store::Foundation::Contracts::Vocabulary::IPC::Tasks::Execute_Task::Const),

	("Tasks_Get_Task_Execution", Store::Foundation::Contracts::Vocabulary::IPC::Tasks::Get_Task_Execution::Const),

	("Tasks_Get_Tasks", Store::Foundation::Contracts::Vocabulary::IPC::Tasks::Get_Tasks::Const),

	("Terminal_Create", Store::Foundation::Contracts::Vocabulary::IPC::Terminal::Create::Const),

	("Terminal_Dispose", Store::Foundation::Contracts::Vocabulary::IPC::Terminal::Dispose::Const),

	("Terminal_Hide", Store::Foundation::Contracts::Vocabulary::IPC::Terminal::Hide::Const),

	("Terminal_Layout_Info", Store::Foundation::Contracts::Vocabulary::IPC::Terminal::Layout_Info::Const),

	("Terminal_Send_Text", Store::Foundation::Contracts::Vocabulary::IPC::Terminal::Send_Text::Const),

	("Terminal_Show", Store::Foundation::Contracts::Vocabulary::IPC::Terminal::Show::Const),

	("Text_Open", Store::Foundation::Contracts::Vocabulary::IPC::Text::Open::Const),

	("Text_File_Read", Store::Foundation::Contracts::Vocabulary::IPC::Text_File::Read::Const),

	("Text_File_Save", Store::Foundation::Contracts::Vocabulary::IPC::Text_File::Save::Const),

	("Text_File_Write", Store::Foundation::Contracts::Vocabulary::IPC::Text_File::Write::Const),

	("Themes_Get_Color_Theme", Store::Foundation::Contracts::Vocabulary::IPC::Themes::Get_Color_Theme::Const),

	("Tree_Checkbox_Changed", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Checkbox_Changed::Const),

	("Tree_Collapse_Element", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Collapse_Element::Const),

	("Tree_Expand_Element", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Expand_Element::Const),

	("Tree_Get_Children", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Get_Children::Const),

	("Tree_Has_Resolve", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Has_Resolve::Const),

	("Tree_Reveal", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Reveal::Const),

	("Tree_Selection_Changed", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Selection_Changed::Const),

	("Tree_Visibility_Changed", Store::Foundation::Contracts::Vocabulary::IPC::Tree::Visibility_Changed::Const),

	("Update_Apply_Update", Store::Foundation::Contracts::Vocabulary::IPC::Update::Apply_Update::Const),

	("Update_Check_For_Updates", Store::Foundation::Contracts::Vocabulary::IPC::Update::Check_For_Updates::Const),

	("Update_Download_Update", Store::Foundation::Contracts::Vocabulary::IPC::Update::Download_Update::Const),

	("Update_Is_Latest_Version", Store::Foundation::Contracts::Vocabulary::IPC::Update::Is_Latest_Version::Const),

	("Update_Quit_And_Install", Store::Foundation::Contracts::Vocabulary::IPC::Update::Quit_And_Install::Const),

	("URL_Open_External", Store::Foundation::Contracts::Vocabulary::IPC::URL::Open_External::Const),

	("URL_Register_External_URI_Opener", Store::Foundation::Contracts::Vocabulary::IPC::URL::Register_External_URI_Opener::Const),

	("Window_Get_Active_Window_Count", Store::Foundation::Contracts::Vocabulary::IPC::Window::Get_Active_Window_Count::Const),

	("Window_Reveal_Range", Store::Foundation::Contracts::Vocabulary::IPC::Window::Reveal_Range::Const),

	("Window_Set_Title", Store::Foundation::Contracts::Vocabulary::IPC::Window::Set_Title::Const),

	("Workbench_Get_Configuration", Store::Foundation::Contracts::Vocabulary::IPC::Workbench::Get_Configuration::Const),

	("Working_Copy_Get_All_Dirty", Store::Foundation::Contracts::Vocabulary::IPC::Working_Copy::Get_All_Dirty::Const),

	("Working_Copy_Get_Dirty_Count", Store::Foundation::Contracts::Vocabulary::IPC::Working_Copy::Get_Dirty_Count::Const),

	("Working_Copy_Is_Dirty", Store::Foundation::Contracts::Vocabulary::IPC::Working_Copy::Is_Dirty::Const),

	("Working_Copy_Set_Dirty", Store::Foundation::Contracts::Vocabulary::IPC::Working_Copy::Set_Dirty::Const),

	("Workspace_Open_Text_Document", Store::Foundation::Contracts::Vocabulary::IPC::Workspace::Open_Text_Document::Const),

	("Workspaces_Add_Folder", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Add_Folder::Const),

	("Workspaces_Add_Recently_Opened", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Add_Recently_Opened::Const),

	("Workspaces_Add_Work_Space_Folders", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Add_Work_Space_Folders::Const),

	("Workspaces_Clear_Recently_Opened", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Clear_Recently_Opened::Const),

	("Workspaces_Create_Untitled_Workspace", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Create_Untitled_Workspace::Const),

	("Workspaces_Delete_Untitled_Workspace", Store::Foundation::Contracts::Vocabulary::IPC::Workspaces::Delete_Untitled_Workspace::Const),

	("GitHub_Acquire_Anonymous_Client", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Acquire_Anonymous_Client::Const),

	("GitHub_Acquire_Client", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Acquire_Client::Const),

	("GitHub_Release_Client", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Release_Client::Const),

	("GitHub_Request", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Request::Const),

	("GitHub_Cancel_Request", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Cancel_Request::Const),

	("GitHub_Credentials_Resolve_Client", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Credentials_Resolve_Client::Const),

	("GitHub_Credentials_Get_Token", Store::Foundation::Contracts::Vocabulary::IPC::GitHub::Credentials_Get_Token::Const),

	("Local_Transcription_Get_Model_Status", Store::Foundation::Contracts::Vocabulary::IPC::Local_Transcription::Get_Model_Status::Const),

	("Local_Transcription_Import_Model", Store::Foundation::Contracts::Vocabulary::IPC::Local_Transcription::Import_Model::Const),

	("Local_Transcription_Start", Store::Foundation::Contracts::Vocabulary::IPC::Local_Transcription::Start::Const),

	("Local_Transcription_Push_Audio", Store::Foundation::Contracts::Vocabulary::IPC::Local_Transcription::Push_Audio::Const),

	("Local_Transcription_Stop", Store::Foundation::Contracts::Vocabulary::IPC::Local_Transcription::Stop::Const),

	("Local_Transcription_Cancel", Store::Foundation::Contracts::Vocabulary::IPC::Local_Transcription::Cancel::Const),

	("Language_Model_Endpoint_Describe", Store::Foundation::Contracts::Vocabulary::IPC::Language_Model_Endpoint::Describe::Const),

	("Language_Model_Endpoint_Complete", Store::Foundation::Contracts::Vocabulary::IPC::Language_Model_Endpoint::Complete::Const),
];
