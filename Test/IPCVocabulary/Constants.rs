//! # Common::Test::IPCVocabulary::Constants: every Store::Foundation::Vocabulary::IPC constant
//!
//! Every `Store::Foundation::Vocabulary::IPC` constant, as `(name, value)`.

pub(crate) const Const:&[(&str, &str)] = &[
	("Mountain_Invoke", Store::Foundation::Vocabulary::IPC::Mountain_Invoke),

	("Diagnostic_Log", Store::Foundation::Vocabulary::IPC::Diagnostic_Log),

	("Lifecycle_Advance_Phase", Store::Foundation::Vocabulary::IPC::Lifecycle_Advance_Phase),

	("Extensions_Set_Disabled", Store::Foundation::Vocabulary::IPC::Extensions_Set_Disabled),

	("Lifecycle_Get_Phase", Store::Foundation::Vocabulary::IPC::Lifecycle_Get_Phase),

	("Lifecycle_When_Phase", Store::Foundation::Vocabulary::IPC::Lifecycle_When_Phase),

	("Lifecycle_Set_Phase", Store::Foundation::Vocabulary::IPC::Lifecycle_Set_Phase),

	("Lifecycle_Request_Shutdown", Store::Foundation::Vocabulary::IPC::Lifecycle_Request_Shutdown),

	("Extensions_Activate", Store::Foundation::Vocabulary::IPC::Extensions_Activate),

	("Extensions_Download", Store::Foundation::Vocabulary::IPC::Extensions_Download),

	("Extensions_Get", Store::Foundation::Vocabulary::IPC::Extensions_Get),

	("Extensions_Get_All", Store::Foundation::Vocabulary::IPC::Extensions_Get_All),

	("Extensions_Get_Core_Translation", Store::Foundation::Vocabulary::IPC::Extensions_Get_Core_Translation),

	("Extensions_Get_Extensions", Store::Foundation::Vocabulary::IPC::Extensions_Get_Extensions),

	("Extensions_Get_Extensions_Control_Manifest", Store::Foundation::Vocabulary::IPC::Extensions_Get_Extensions_Control_Manifest),

	("Extensions_Get_Installed", Store::Foundation::Vocabulary::IPC::Extensions_Get_Installed),

	("Extensions_Get_Manifest", Store::Foundation::Vocabulary::IPC::Extensions_Get_Manifest),

	("Extensions_Get_Recommendations", Store::Foundation::Vocabulary::IPC::Extensions_Get_Recommendations),

	("Extensions_Get_Uninstalled", Store::Foundation::Vocabulary::IPC::Extensions_Get_Uninstalled),

	("Extensions_Install", Store::Foundation::Vocabulary::IPC::Extensions_Install),

	("Extensions_Is_Active", Store::Foundation::Vocabulary::IPC::Extensions_Is_Active),

	("Extensions_Query", Store::Foundation::Vocabulary::IPC::Extensions_Query),

	("Extensions_Reinstall", Store::Foundation::Vocabulary::IPC::Extensions_Reinstall),

	("Extensions_Reset_Pinned_State_For_All_User_Extensions", Store::Foundation::Vocabulary::IPC::Extensions_Reset_Pinned_State_For_All_User_Extensions),

	("Extensions_Scan_System_Extensions", Store::Foundation::Vocabulary::IPC::Extensions_Scan_System_Extensions),

	("Extensions_Scan_User_Extensions", Store::Foundation::Vocabulary::IPC::Extensions_Scan_User_Extensions),

	("Extensions_Search", Store::Foundation::Vocabulary::IPC::Extensions_Search),

	("Extensions_Uninstall", Store::Foundation::Vocabulary::IPC::Extensions_Uninstall),

	("Extensions_Update_Metadata", Store::Foundation::Vocabulary::IPC::Extensions_Update_Metadata),

	("Git_Cancel", Store::Foundation::Vocabulary::IPC::Git_Cancel),

	("Git_Checkout", Store::Foundation::Vocabulary::IPC::Git_Checkout),

	("Git_Clone", Store::Foundation::Vocabulary::IPC::Git_Clone),

	("Git_Exec", Store::Foundation::Vocabulary::IPC::Git_Exec),

	("Git_Fetch", Store::Foundation::Vocabulary::IPC::Git_Fetch),

	("Git_Is_Available", Store::Foundation::Vocabulary::IPC::Git_Is_Available),

	("Git_Pull", Store::Foundation::Vocabulary::IPC::Git_Pull),

	("Git_Push", Store::Foundation::Vocabulary::IPC::Git_Push),

	("Git_Rev_List_Count", Store::Foundation::Vocabulary::IPC::Git_Rev_List_Count),

	("Git_Rev_Parse", Store::Foundation::Vocabulary::IPC::Git_Rev_Parse),

	("History_Can_Go_Back", Store::Foundation::Vocabulary::IPC::History_Can_Go_Back),

	("History_Can_Go_Forward", Store::Foundation::Vocabulary::IPC::History_Can_Go_Forward),

	("History_Clear", Store::Foundation::Vocabulary::IPC::History_Clear),

	("History_Get_Stack", Store::Foundation::Vocabulary::IPC::History_Get_Stack),

	("History_Go_Back", Store::Foundation::Vocabulary::IPC::History_Go_Back),

	("History_Go_Forward", Store::Foundation::Vocabulary::IPC::History_Go_Forward),

	("History_Push", Store::Foundation::Vocabulary::IPC::History_Push),

	("Label_Get_Base", Store::Foundation::Vocabulary::IPC::Label_Get_Base),

	("Label_Get_URI", Store::Foundation::Vocabulary::IPC::Label_Get_URI),

	("Label_Get_Workspace", Store::Foundation::Vocabulary::IPC::Label_Get_Workspace),

	("Output_Append_Line", Store::Foundation::Vocabulary::IPC::Output_Append_Line),

	("Output_Clear", Store::Foundation::Vocabulary::IPC::Output_Clear),

	("Output_Create", Store::Foundation::Vocabulary::IPC::Output_Create),

	("Output_Dispose", Store::Foundation::Vocabulary::IPC::Output_Dispose),

	("Output_Replace", Store::Foundation::Vocabulary::IPC::Output_Replace),

	("Output_Show", Store::Foundation::Vocabulary::IPC::Output_Show),

	("Search_Cancel", Store::Foundation::Vocabulary::IPC::Search_Cancel),

	("Search_Clear_Cache", Store::Foundation::Vocabulary::IPC::Search_Clear_Cache),

	("Search_File_Search", Store::Foundation::Vocabulary::IPC::Search_File_Search),

	("Search_Find_Files", Store::Foundation::Vocabulary::IPC::Search_Find_Files),

	("Search_Find_In_Files", Store::Foundation::Vocabulary::IPC::Search_Find_In_Files),

	("Search_On_Did_Change_Result", Store::Foundation::Vocabulary::IPC::Search_On_Did_Change_Result),

	("Search_Search_File", Store::Foundation::Vocabulary::IPC::Search_Search_File),

	("Search_Search_Text", Store::Foundation::Vocabulary::IPC::Search_Search_Text),

	("Search_Text_Search", Store::Foundation::Vocabulary::IPC::Search_Text_Search),

	("Themes_Get_Active", Store::Foundation::Vocabulary::IPC::Themes_Get_Active),

	("Themes_List", Store::Foundation::Vocabulary::IPC::Themes_List),

	("Themes_Set", Store::Foundation::Vocabulary::IPC::Themes_Set),

	("Workspaces_Enter_Workspace", Store::Foundation::Vocabulary::IPC::Workspaces_Enter_Workspace),

	("Workspaces_Get_Dirty_Workspaces", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces),

	("Workspaces_Get_Folders", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Folders),

	("Workspaces_Get_Name", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Name),

	("Workspaces_Get_Recently_Opened", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Recently_Opened),

	("Workspaces_Get_Work_Space_Name", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Work_Space_Name),

	("Workspaces_Get_Workspace", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace),

	("Workspaces_Get_Workspace_Folders", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Folders),

	("Workspaces_Get_Workspace_Identifier", Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier),

	("Workspaces_On_Did_Change_Workspace_Folders", Store::Foundation::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Folders),

	("Workspaces_On_Did_Change_Workspace_Name", Store::Foundation::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Name),

	("Workspaces_Remove_Folder", Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder),

	("Workspaces_Remove_Recently_Opened", Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Recently_Opened),

	("Workspaces_Remove_Work_Space_Folders", Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders),

	("Auth_Create_Session", Store::Foundation::Vocabulary::IPC::Auth_Create_Session),

	("Auth_Get_Sessions", Store::Foundation::Vocabulary::IPC::Auth_Get_Sessions),

	("Auth_Remove_Session", Store::Foundation::Vocabulary::IPC::Auth_Remove_Session),

	("Auth_Validate_Token", Store::Foundation::Vocabulary::IPC::Auth_Validate_Token),

	("Browser_View_Close_Dev_Tools", Store::Foundation::Vocabulary::IPC::Browser_View_Close_Dev_Tools),

	("Browser_View_Get_Browser_Views", Store::Foundation::Vocabulary::IPC::Browser_View_Get_Browser_Views),

	("Browser_View_Open_Dev_Tools", Store::Foundation::Vocabulary::IPC::Browser_View_Open_Dev_Tools),

	("Browser_View_Update_Configuration", Store::Foundation::Vocabulary::IPC::Browser_View_Update_Configuration),

	("Browser_View_Update_Keybindings", Store::Foundation::Vocabulary::IPC::Browser_View_Update_Keybindings),

	("Browser_View_Update_Theme", Store::Foundation::Vocabulary::IPC::Browser_View_Update_Theme),

	("Cocoon_Extension_Host_Message", Store::Foundation::Vocabulary::IPC::Cocoon_Extension_Host_Message),

	("Commands_Execute", Store::Foundation::Vocabulary::IPC::Commands_Execute),

	("Commands_Execute_Command", Store::Foundation::Vocabulary::IPC::Commands_Execute_Command),

	("Commands_Get_All", Store::Foundation::Vocabulary::IPC::Commands_Get_All),

	("Commands_Get_Commands", Store::Foundation::Vocabulary::IPC::Commands_Get_Commands),

	("Commands_On_Did_Execute_Command", Store::Foundation::Vocabulary::IPC::Commands_On_Did_Execute_Command),

	("Commands_On_Did_Register_Command", Store::Foundation::Vocabulary::IPC::Commands_On_Did_Register_Command),

	("Commands_Register_Command", Store::Foundation::Vocabulary::IPC::Commands_Register_Command),

	("Commands_Unregister_Command", Store::Foundation::Vocabulary::IPC::Commands_Unregister_Command),

	("Configuration_Get", Store::Foundation::Vocabulary::IPC::Configuration_Get),

	("Configuration_Get_Value", Store::Foundation::Vocabulary::IPC::Configuration_Get_Value),

	("Configuration_Inspect", Store::Foundation::Vocabulary::IPC::Configuration_Inspect),

	("Configuration_Lookup", Store::Foundation::Vocabulary::IPC::Configuration_Lookup),

	("Configuration_On_Did_Change", Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change),

	("Configuration_Update", Store::Foundation::Vocabulary::IPC::Configuration_Update),

	("Configuration_Update_Value", Store::Foundation::Vocabulary::IPC::Configuration_Update_Value),

	("Debug_Add_Breakpoints", Store::Foundation::Vocabulary::IPC::Debug_Add_Breakpoints),

	("Debug_As_Debug_Source_URI", Store::Foundation::Vocabulary::IPC::Debug_As_Debug_Source_URI),

	("Debug_Get_Breakpoints", Store::Foundation::Vocabulary::IPC::Debug_Get_Breakpoints),

	("Debug_Get_Sessions", Store::Foundation::Vocabulary::IPC::Debug_Get_Sessions),

	("Debug_Remove_Breakpoints", Store::Foundation::Vocabulary::IPC::Debug_Remove_Breakpoints),

	("Debug_Start_Debugging", Store::Foundation::Vocabulary::IPC::Debug_Start_Debugging),

	("Debug_Stop_Debugging", Store::Foundation::Vocabulary::IPC::Debug_Stop_Debugging),

	("Decorations_Clear", Store::Foundation::Vocabulary::IPC::Decorations_Clear),

	("Decorations_Get", Store::Foundation::Vocabulary::IPC::Decorations_Get),

	("Decorations_Get_Many", Store::Foundation::Vocabulary::IPC::Decorations_Get_Many),

	("Decorations_Set", Store::Foundation::Vocabulary::IPC::Decorations_Set),

	("Diagnostic_Get_Boot_Marks", Store::Foundation::Vocabulary::IPC::Diagnostic_Get_Boot_Marks),

	("Editor_Reveal_Range", Store::Foundation::Vocabulary::IPC::Editor_Reveal_Range),

	("Encryption_Decrypt", Store::Foundation::Vocabulary::IPC::Encryption_Decrypt),

	("Encryption_Encrypt", Store::Foundation::Vocabulary::IPC::Encryption_Encrypt),

	("Env_As_External_URI", Store::Foundation::Vocabulary::IPC::Env_As_External_URI),

	("Env_Resolve_External_URI", Store::Foundation::Vocabulary::IPC::Env_Resolve_External_URI),

	("Environment_Get", Store::Foundation::Vocabulary::IPC::Environment_Get),

	("Extension_Host_Starter_Create_Extension_Host", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Create_Extension_Host),

	("Extension_Host_Starter_Get_Exit_Info", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Get_Exit_Info),

	("Extension_Host_Starter_Kill", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Kill),

	("Extension_Host_Starter_Start", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Start),

	("Extension_Host_Starter_Wait_For_Exit", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Wait_For_Exit),

	("Extensionhostdebugservice_Attach_Session", Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Attach_Session),

	("Extensionhostdebugservice_Close", Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Close),

	("Extensionhostdebugservice_Reload", Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Reload),

	("Extensionhostdebugservice_Terminate_Session", Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Terminate_Session),

	("Extension_Lock_Acquire", Store::Foundation::Vocabulary::IPC::Extension_Lock_Acquire),

	("Extension_Lock_Release", Store::Foundation::Vocabulary::IPC::Extension_Lock_Release),

	("File_Clone_File", Store::Foundation::Vocabulary::IPC::File_Clone_File),

	("File_Close", Store::Foundation::Vocabulary::IPC::File_Close),

	("File_Copy", Store::Foundation::Vocabulary::IPC::File_Copy),

	("File_Delete", Store::Foundation::Vocabulary::IPC::File_Delete),

	("File_Exists", Store::Foundation::Vocabulary::IPC::File_Exists),

	("File_Mkdir", Store::Foundation::Vocabulary::IPC::File_Mkdir),

	("File_Move", Store::Foundation::Vocabulary::IPC::File_Move),

	("File_Open", Store::Foundation::Vocabulary::IPC::File_Open),

	("File_Read", Store::Foundation::Vocabulary::IPC::File_Read),

	("File_Read_Binary", Store::Foundation::Vocabulary::IPC::File_Read_Binary),

	("File_Read_File", Store::Foundation::Vocabulary::IPC::File_Read_File),

	("File_Readdir", Store::Foundation::Vocabulary::IPC::File_Readdir),

	("File_Realpath", Store::Foundation::Vocabulary::IPC::File_Realpath),

	("File_Rename", Store::Foundation::Vocabulary::IPC::File_Rename),

	("File_Stat", Store::Foundation::Vocabulary::IPC::File_Stat),

	("File_Unwatch", Store::Foundation::Vocabulary::IPC::File_Unwatch),

	("File_Watch", Store::Foundation::Vocabulary::IPC::File_Watch),

	("File_Write", Store::Foundation::Vocabulary::IPC::File_Write),

	("File_Write_Binary", Store::Foundation::Vocabulary::IPC::File_Write_Binary),

	("File_Write_File", Store::Foundation::Vocabulary::IPC::File_Write_File),

	("File_Managed_Settings_Get_Managed_Settings", Store::Foundation::Vocabulary::IPC::File_Managed_Settings_Get_Managed_Settings),

	("File_Managed_Settings_Get_Raw_Managed_Settings", Store::Foundation::Vocabulary::IPC::File_Managed_Settings_Get_Raw_Managed_Settings),

	("Keybinding_Add", Store::Foundation::Vocabulary::IPC::Keybinding_Add),

	("Keybinding_Evaluate_When", Store::Foundation::Vocabulary::IPC::Keybinding_Evaluate_When),

	("Keybinding_Get_All", Store::Foundation::Vocabulary::IPC::Keybinding_Get_All),

	("Keybinding_Lookup", Store::Foundation::Vocabulary::IPC::Keybinding_Lookup),

	("Keybinding_Remove", Store::Foundation::Vocabulary::IPC::Keybinding_Remove),

	("Keybinding_Resolve", Store::Foundation::Vocabulary::IPC::Keybinding_Resolve),

	("Language_Cancel_Request", Store::Foundation::Vocabulary::IPC::Language_Cancel_Request),

	("Language_Get_Languages", Store::Foundation::Vocabulary::IPC::Language_Get_Languages),

	("Language_Prepare_Call_Hierarchy", Store::Foundation::Vocabulary::IPC::Language_Prepare_Call_Hierarchy),

	("Language_Prepare_Type_Hierarchy", Store::Foundation::Vocabulary::IPC::Language_Prepare_Type_Hierarchy),

	("Language_Provide_Call_Hierarchy_Incoming_Calls", Store::Foundation::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Incoming_Calls),

	("Language_Provide_Call_Hierarchy_Outgoing_Calls", Store::Foundation::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Outgoing_Calls),

	("Language_Provide_Inline_Completions", Store::Foundation::Vocabulary::IPC::Language_Provide_Inline_Completions),

	("Language_Provide_Linked_Editing_Ranges", Store::Foundation::Vocabulary::IPC::Language_Provide_Linked_Editing_Ranges),

	("Language_Provide_Type_Hierarchy_Subtypes", Store::Foundation::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Subtypes),

	("Language_Provide_Type_Hierarchy_Supertypes", Store::Foundation::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Supertypes),

	("Languages_Get_All", Store::Foundation::Vocabulary::IPC::Languages_Get_All),

	("Languages_Get_Encoded_Language_ID", Store::Foundation::Vocabulary::IPC::Languages_Get_Encoded_Language_ID),

	("Languages_Get_Languages", Store::Foundation::Vocabulary::IPC::Languages_Get_Languages),

	("Local_PTY_Accept_Detach_Instance_Reply", Store::Foundation::Vocabulary::IPC::Local_PTY_Accept_Detach_Instance_Reply),

	("Local_PTY_Acknowledge_Data_Event", Store::Foundation::Vocabulary::IPC::Local_PTY_Acknowledge_Data_Event),

	("Local_PTY_Attach_To_Process", Store::Foundation::Vocabulary::IPC::Local_PTY_Attach_To_Process),

	("Local_PTY_Clear_Buffer", Store::Foundation::Vocabulary::IPC::Local_PTY_Clear_Buffer),

	("Local_PTY_Create_Process", Store::Foundation::Vocabulary::IPC::Local_PTY_Create_Process),

	("Local_PTY_Detach_From_Process", Store::Foundation::Vocabulary::IPC::Local_PTY_Detach_From_Process),

	("Local_PTY_Dispose", Store::Foundation::Vocabulary::IPC::Local_PTY_Dispose),

	("Local_PTY_Free_Port_Kill_Process", Store::Foundation::Vocabulary::IPC::Local_PTY_Free_Port_Kill_Process),

	("Local_PTY_Get_Backend_OS", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Backend_OS),

	("Local_PTY_Get_CWD", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_CWD),

	("Local_PTY_Get_Default_System_Shell", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Default_System_Shell),

	("Local_PTY_Get_Environment", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Environment),

	("Local_PTY_Get_Initial_CWD", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Initial_CWD),

	("Local_PTY_Get_Latency", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Latency),

	("Local_PTY_Get_Performance_Marks", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Performance_Marks),

	("Local_PTY_Get_Profiles", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Profiles),

	("Local_PTY_Get_Revived_PTY_New_ID", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Revived_PTY_New_ID),

	("Local_PTY_Get_Terminal_Layout_Info", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Terminal_Layout_Info),

	("Local_PTY_Get_WSL_Path", Store::Foundation::Vocabulary::IPC::Local_PTY_Get_WSL_Path),

	("Local_PTY_Input", Store::Foundation::Vocabulary::IPC::Local_PTY_Input),

	("Local_PTY_Install_Auto_Reply", Store::Foundation::Vocabulary::IPC::Local_PTY_Install_Auto_Reply),

	("Local_PTY_List_Processes", Store::Foundation::Vocabulary::IPC::Local_PTY_List_Processes),

	("Local_PTY_Orphan_Question_Reply", Store::Foundation::Vocabulary::IPC::Local_PTY_Orphan_Question_Reply),

	("Local_PTY_Process_Binary", Store::Foundation::Vocabulary::IPC::Local_PTY_Process_Binary),

	("Local_PTY_Reduce_Connection_Grace_Time", Store::Foundation::Vocabulary::IPC::Local_PTY_Reduce_Connection_Grace_Time),

	("Local_PTY_Refresh_Property", Store::Foundation::Vocabulary::IPC::Local_PTY_Refresh_Property),

	("Local_PTY_Request_Detach_Instance", Store::Foundation::Vocabulary::IPC::Local_PTY_Request_Detach_Instance),

	("Local_PTY_Resize", Store::Foundation::Vocabulary::IPC::Local_PTY_Resize),

	("Local_PTY_Revive_Terminal_Processes", Store::Foundation::Vocabulary::IPC::Local_PTY_Revive_Terminal_Processes),

	("Local_PTY_Send_Signal", Store::Foundation::Vocabulary::IPC::Local_PTY_Send_Signal),

	("Local_PTY_Serialize_Terminal_State", Store::Foundation::Vocabulary::IPC::Local_PTY_Serialize_Terminal_State),

	("Local_PTY_Set_Active", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Active),

	("Local_PTY_Set_CWD", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_CWD),

	("Local_PTY_Set_Interacted", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Interacted),

	("Local_PTY_Set_Next_Command_ID", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Next_Command_ID),

	("Local_PTY_Set_Parent_Window", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Parent_Window),

	("Local_PTY_Set_Shell_Integration_Active", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Shell_Integration_Active),

	("Local_PTY_Set_Terminal_Layout_Info", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Terminal_Layout_Info),

	("Local_PTY_Set_Unicode_Version", Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Unicode_Version),

	("Local_PTY_Shell_Execution_End", Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_End),

	("Local_PTY_Shell_Execution_Start", Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_Start),

	("Local_PTY_Shutdown", Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown),

	("Local_PTY_Shutdown_All", Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown_All),

	("Local_PTY_Spawn", Store::Foundation::Vocabulary::IPC::Local_PTY_Spawn),

	("Local_PTY_Start", Store::Foundation::Vocabulary::IPC::Local_PTY_Start),

	("Local_PTY_Uninstall_All_Auto_Replies", Store::Foundation::Vocabulary::IPC::Local_PTY_Uninstall_All_Auto_Replies),

	("Local_PTY_Update_Icon", Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Icon),

	("Local_PTY_Update_Property", Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Property),

	("Local_PTY_Update_Title", Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Title),

	("Local_PTY_Write", Store::Foundation::Vocabulary::IPC::Local_PTY_Write),

	("Log_Create_Logger", Store::Foundation::Vocabulary::IPC::Log_Create_Logger),

	("Log_Register_Logger", Store::Foundation::Vocabulary::IPC::Log_Register_Logger),

	("Logger_Create_Logger", Store::Foundation::Vocabulary::IPC::Logger_Create_Logger),

	("Logger_Critical", Store::Foundation::Vocabulary::IPC::Logger_Critical),

	("Logger_Debug", Store::Foundation::Vocabulary::IPC::Logger_Debug),

	("Logger_Deregister_Logger", Store::Foundation::Vocabulary::IPC::Logger_Deregister_Logger),

	("Logger_Error", Store::Foundation::Vocabulary::IPC::Logger_Error),

	("Logger_Flush", Store::Foundation::Vocabulary::IPC::Logger_Flush),

	("Logger_Get_Level", Store::Foundation::Vocabulary::IPC::Logger_Get_Level),

	("Logger_Get_Registered_Loggers", Store::Foundation::Vocabulary::IPC::Logger_Get_Registered_Loggers),

	("Logger_Info", Store::Foundation::Vocabulary::IPC::Logger_Info),

	("Logger_Log", Store::Foundation::Vocabulary::IPC::Logger_Log),

	("Logger_Register_Logger", Store::Foundation::Vocabulary::IPC::Logger_Register_Logger),

	("Logger_Set_Level", Store::Foundation::Vocabulary::IPC::Logger_Set_Level),

	("Logger_Set_Visibility", Store::Foundation::Vocabulary::IPC::Logger_Set_Visibility),

	("Logger_Trace", Store::Foundation::Vocabulary::IPC::Logger_Trace),

	("Logger_Warn", Store::Foundation::Vocabulary::IPC::Logger_Warn),

	("Menubar_Update_Menubar", Store::Foundation::Vocabulary::IPC::Menubar_Update_Menubar),

	("Model_Close", Store::Foundation::Vocabulary::IPC::Model_Close),

	("Model_Get", Store::Foundation::Vocabulary::IPC::Model_Get),

	("Model_Get_All", Store::Foundation::Vocabulary::IPC::Model_Get_All),

	("Model_Open", Store::Foundation::Vocabulary::IPC::Model_Open),

	("Model_Revert", Store::Foundation::Vocabulary::IPC::Model_Revert),

	("Model_Set_Encoding", Store::Foundation::Vocabulary::IPC::Model_Set_Encoding),

	("Model_Set_Readonly", Store::Foundation::Vocabulary::IPC::Model_Set_Readonly),

	("Model_Update_Content", Store::Foundation::Vocabulary::IPC::Model_Update_Content),

	("Native_Open_External", Store::Foundation::Vocabulary::IPC::Native_Open_External),

	("Native_Show_Item_In_Folder", Store::Foundation::Vocabulary::IPC::Native_Show_Item_In_Folder),

	("Native_Host_Close_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Close_Window),

	("Native_Host_Exit", Store::Foundation::Vocabulary::IPC::Native_Host_Exit),

	("Native_Host_Find_Free_Port", Store::Foundation::Vocabulary::IPC::Native_Host_Find_Free_Port),

	("Native_Host_Focus_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Focus_Window),

	("Native_Host_Get_Active_Window_ID", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Active_Window_ID),

	("Native_Host_Get_Current_Thermal_State", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Current_Thermal_State),

	("Native_Host_Get_Cursor_Screen_Point", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Cursor_Screen_Point),

	("Native_Host_Get_Environment_Paths", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Environment_Paths),

	("Native_Host_Get_OS_Color_Scheme", Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Color_Scheme),

	("Native_Host_Get_OS_Properties", Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Properties),

	("Native_Host_Get_OS_Statistics", Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Statistics),

	("Native_Host_Get_OS_Virtual_Machine_Hint", Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Virtual_Machine_Hint),

	("Native_Host_Get_Process_ID", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Process_ID),

	("Native_Host_Get_System_Idle_State", Store::Foundation::Vocabulary::IPC::Native_Host_Get_System_Idle_State),

	("Native_Host_Get_System_Idle_Time", Store::Foundation::Vocabulary::IPC::Native_Host_Get_System_Idle_Time),

	("Native_Host_Get_Web_Socket_Config", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Web_Socket_Config),

	("Native_Host_Get_Window_Count", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Window_Count),

	("Native_Host_Get_Windows", Store::Foundation::Vocabulary::IPC::Native_Host_Get_Windows),

	("Native_Host_Has_Clipboard", Store::Foundation::Vocabulary::IPC::Native_Host_Has_Clipboard),

	("Native_Host_Has_WSL_Feature_Installed", Store::Foundation::Vocabulary::IPC::Native_Host_Has_WSL_Feature_Installed),

	("Native_Host_Install_Shell_Command", Store::Foundation::Vocabulary::IPC::Native_Host_Install_Shell_Command),

	("Native_Host_Is_Admin", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Admin),

	("Native_Host_Is_Full_Screen", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Full_Screen),

	("Native_Host_Is_Maximized", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Maximized),

	("Native_Host_Is_On_Battery_Power", Store::Foundation::Vocabulary::IPC::Native_Host_Is_On_Battery_Power),

	("Native_Host_Is_Port_Free", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Port_Free),

	("Native_Host_Is_Power_Save_Blocker_Started", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Power_Save_Blocker_Started),

	("Native_Host_Is_Running_Under_ARM64_Translation", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Running_Under_ARM64_Translation),

	("Native_Host_Is_Window_Always_On_Top", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Window_Always_On_Top),

	("Native_Host_Kill_Process", Store::Foundation::Vocabulary::IPC::Native_Host_Kill_Process),

	("Native_Host_Load_Certificates", Store::Foundation::Vocabulary::IPC::Native_Host_Load_Certificates),

	("Native_Host_Lookup_Authorization", Store::Foundation::Vocabulary::IPC::Native_Host_Lookup_Authorization),

	("Native_Host_Lookup_Kerberos_Authorization", Store::Foundation::Vocabulary::IPC::Native_Host_Lookup_Kerberos_Authorization),

	("Native_Host_Maximize_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Maximize_Window),

	("Native_Host_Merge_All_Window_Tabs", Store::Foundation::Vocabulary::IPC::Native_Host_Merge_All_Window_Tabs),

	("Native_Host_Minimize_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Minimize_Window),

	("Native_Host_Move_Item_To_Trash", Store::Foundation::Vocabulary::IPC::Native_Host_Move_Item_To_Trash),

	("Native_Host_Move_Window_Tab_To_New_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Move_Window_Tab_To_New_Window),

	("Native_Host_Move_Window_Top", Store::Foundation::Vocabulary::IPC::Native_Host_Move_Window_Top),

	("Native_Host_New_Window_Tab", Store::Foundation::Vocabulary::IPC::Native_Host_New_Window_Tab),

	("Native_Host_Notify_Ready", Store::Foundation::Vocabulary::IPC::Native_Host_Notify_Ready),

	("Native_Host_On_Did_Change_Maximize_State", Store::Foundation::Vocabulary::IPC::Native_Host_On_Did_Change_Maximize_State),

	("Native_Host_Open_Agents_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Open_Agents_Window),

	("Native_Host_Open_Auxiliary_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Open_Auxiliary_Window),

	("Native_Host_Open_Dev_Tools", Store::Foundation::Vocabulary::IPC::Native_Host_Open_Dev_Tools),

	("Native_Host_Open_Dev_Tools_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Open_Dev_Tools_Window),

	("Native_Host_Open_External", Store::Foundation::Vocabulary::IPC::Native_Host_Open_External),

	("Native_Host_Pick_File_And_Open", Store::Foundation::Vocabulary::IPC::Native_Host_Pick_File_And_Open),

	("Native_Host_Pick_File_Folder_And_Open", Store::Foundation::Vocabulary::IPC::Native_Host_Pick_File_Folder_And_Open),

	("Native_Host_Pick_Folder_And_Open", Store::Foundation::Vocabulary::IPC::Native_Host_Pick_Folder_And_Open),

	("Native_Host_Pick_Workspace_And_Open", Store::Foundation::Vocabulary::IPC::Native_Host_Pick_Workspace_And_Open),

	("Native_Host_Position_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Position_Window),

	("Native_Host_Quit", Store::Foundation::Vocabulary::IPC::Native_Host_Quit),

	("Native_Host_Read_Clipboard_Buffer", Store::Foundation::Vocabulary::IPC::Native_Host_Read_Clipboard_Buffer),

	("Native_Host_Read_Clipboard_Find_Text", Store::Foundation::Vocabulary::IPC::Native_Host_Read_Clipboard_Find_Text),

	("Native_Host_Read_Clipboard_Text", Store::Foundation::Vocabulary::IPC::Native_Host_Read_Clipboard_Text),

	("Native_Host_Read_Image", Store::Foundation::Vocabulary::IPC::Native_Host_Read_Image),

	("Native_Host_Relaunch", Store::Foundation::Vocabulary::IPC::Native_Host_Relaunch),

	("Native_Host_Reload", Store::Foundation::Vocabulary::IPC::Native_Host_Reload),

	("Native_Host_Resolve_Proxy", Store::Foundation::Vocabulary::IPC::Native_Host_Resolve_Proxy),

	("Native_Host_Save_Window_Splash", Store::Foundation::Vocabulary::IPC::Native_Host_Save_Window_Splash),

	("Native_Host_Set_Background_Throttling", Store::Foundation::Vocabulary::IPC::Native_Host_Set_Background_Throttling),

	("Native_Host_Set_Document_Edited", Store::Foundation::Vocabulary::IPC::Native_Host_Set_Document_Edited),

	("Native_Host_Set_Minimum_Size", Store::Foundation::Vocabulary::IPC::Native_Host_Set_Minimum_Size),

	("Native_Host_Set_Represented_Filename", Store::Foundation::Vocabulary::IPC::Native_Host_Set_Represented_Filename),

	("Native_Host_Set_Title", Store::Foundation::Vocabulary::IPC::Native_Host_Set_Title),

	("Native_Host_Set_Window_Always_On_Top", Store::Foundation::Vocabulary::IPC::Native_Host_Set_Window_Always_On_Top),

	("Native_Host_Show_Item_In_Folder", Store::Foundation::Vocabulary::IPC::Native_Host_Show_Item_In_Folder),

	("Native_Host_Show_Message_Box", Store::Foundation::Vocabulary::IPC::Native_Host_Show_Message_Box),

	("Native_Host_Show_Next_Window_Tab", Store::Foundation::Vocabulary::IPC::Native_Host_Show_Next_Window_Tab),

	("Native_Host_Show_Open_Dialog", Store::Foundation::Vocabulary::IPC::Native_Host_Show_Open_Dialog),

	("Native_Host_Show_Previous_Window_Tab", Store::Foundation::Vocabulary::IPC::Native_Host_Show_Previous_Window_Tab),

	("Native_Host_Show_Save_Dialog", Store::Foundation::Vocabulary::IPC::Native_Host_Show_Save_Dialog),

	("Native_Host_Start_Power_Save_Blocker", Store::Foundation::Vocabulary::IPC::Native_Host_Start_Power_Save_Blocker),

	("Native_Host_Stop_Power_Save_Blocker", Store::Foundation::Vocabulary::IPC::Native_Host_Stop_Power_Save_Blocker),

	("Native_Host_Toggle_Dev_Tools", Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Dev_Tools),

	("Native_Host_Toggle_Full_Screen", Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Full_Screen),

	("Native_Host_Toggle_Window_Always_On_Top", Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Window_Always_On_Top),

	("Native_Host_Toggle_Window_Tabs_Bar", Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Window_Tabs_Bar),

	("Native_Host_Trigger_Paste", Store::Foundation::Vocabulary::IPC::Native_Host_Trigger_Paste),

	("Native_Host_Uninstall_Shell_Command", Store::Foundation::Vocabulary::IPC::Native_Host_Uninstall_Shell_Command),

	("Native_Host_Unmaximize_Window", Store::Foundation::Vocabulary::IPC::Native_Host_Unmaximize_Window),

	("Native_Host_Update_Touch_Bar", Store::Foundation::Vocabulary::IPC::Native_Host_Update_Touch_Bar),

	("Native_Host_Update_Window_Accent_Color", Store::Foundation::Vocabulary::IPC::Native_Host_Update_Window_Accent_Color),

	("Native_Host_Update_Window_Controls", Store::Foundation::Vocabulary::IPC::Native_Host_Update_Window_Controls),

	("Native_Host_Write_Clipboard_Buffer", Store::Foundation::Vocabulary::IPC::Native_Host_Write_Clipboard_Buffer),

	("Native_Host_Write_Clipboard_Find_Text", Store::Foundation::Vocabulary::IPC::Native_Host_Write_Clipboard_Find_Text),

	("Native_Host_Write_Clipboard_Text", Store::Foundation::Vocabulary::IPC::Native_Host_Write_Clipboard_Text),

	("Native_Managed_Settings_Get_Managed_Settings", Store::Foundation::Vocabulary::IPC::Native_Managed_Settings_Get_Managed_Settings),

	("Native_Managed_Settings_Update_Policy_Definitions", Store::Foundation::Vocabulary::IPC::Native_Managed_Settings_Update_Policy_Definitions),

	("Notification_End_Progress", Store::Foundation::Vocabulary::IPC::Notification_End_Progress),

	("Notification_Show", Store::Foundation::Vocabulary::IPC::Notification_Show),

	("Notification_Show_Progress", Store::Foundation::Vocabulary::IPC::Notification_Show_Progress),

	("Notification_Update_Progress", Store::Foundation::Vocabulary::IPC::Notification_Update_Progress),

	("Output_Append", Store::Foundation::Vocabulary::IPC::Output_Append),

	("Process_Get_Arch", Store::Foundation::Vocabulary::IPC::Process_Get_Arch),

	("Process_Get_CPU_Info", Store::Foundation::Vocabulary::IPC::Process_Get_CPU_Info),

	("Process_Get_Exec_Path", Store::Foundation::Vocabulary::IPC::Process_Get_Exec_Path),

	("Process_Get_Memory_Info", Store::Foundation::Vocabulary::IPC::Process_Get_Memory_Info),

	("Process_Get_PID", Store::Foundation::Vocabulary::IPC::Process_Get_PID),

	("Process_Get_Platform", Store::Foundation::Vocabulary::IPC::Process_Get_Platform),

	("Progress_Begin", Store::Foundation::Vocabulary::IPC::Progress_Begin),

	("Progress_End", Store::Foundation::Vocabulary::IPC::Progress_End),

	("Progress_Report", Store::Foundation::Vocabulary::IPC::Progress_Report),

	("Quick_Input_Show_Input_Box", Store::Foundation::Vocabulary::IPC::Quick_Input_Show_Input_Box),

	("Quick_Input_Show_Quick_Pick", Store::Foundation::Vocabulary::IPC::Quick_Input_Show_Quick_Pick),

	("SCM_Create_Source_Control", Store::Foundation::Vocabulary::IPC::SCM_Create_Source_Control),

	("SCM_Get_Source_Controls", Store::Foundation::Vocabulary::IPC::SCM_Get_Source_Controls),

	("SCM_Set_Active_Provider", Store::Foundation::Vocabulary::IPC::SCM_Set_Active_Provider),

	("Storage_Close", Store::Foundation::Vocabulary::IPC::Storage_Close),

	("Storage_Delete", Store::Foundation::Vocabulary::IPC::Storage_Delete),

	("Storage_Get", Store::Foundation::Vocabulary::IPC::Storage_Get),

	("Storage_Get_Items", Store::Foundation::Vocabulary::IPC::Storage_Get_Items),

	("Storage_Is_Used", Store::Foundation::Vocabulary::IPC::Storage_Is_Used),

	("Storage_Keys", Store::Foundation::Vocabulary::IPC::Storage_Keys),

	("Storage_Log_Storage", Store::Foundation::Vocabulary::IPC::Storage_Log_Storage),

	("Storage_On_Did_Change_Items", Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items),

	("Storage_Optimize", Store::Foundation::Vocabulary::IPC::Storage_Optimize),

	("Storage_Set", Store::Foundation::Vocabulary::IPC::Storage_Set),

	("Storage_Update_Items", Store::Foundation::Vocabulary::IPC::Storage_Update_Items),

	("Tasks_Execute_Task", Store::Foundation::Vocabulary::IPC::Tasks_Execute_Task),

	("Tasks_Get_Task_Execution", Store::Foundation::Vocabulary::IPC::Tasks_Get_Task_Execution),

	("Tasks_Get_Tasks", Store::Foundation::Vocabulary::IPC::Tasks_Get_Tasks),

	("Terminal_Create", Store::Foundation::Vocabulary::IPC::Terminal_Create),

	("Terminal_Dispose", Store::Foundation::Vocabulary::IPC::Terminal_Dispose),

	("Terminal_Hide", Store::Foundation::Vocabulary::IPC::Terminal_Hide),

	("Terminal_Layout_Info", Store::Foundation::Vocabulary::IPC::Terminal_Layout_Info),

	("Terminal_Send_Text", Store::Foundation::Vocabulary::IPC::Terminal_Send_Text),

	("Terminal_Show", Store::Foundation::Vocabulary::IPC::Terminal_Show),

	("Text_Open", Store::Foundation::Vocabulary::IPC::Text_Open),

	("Text_File_Read", Store::Foundation::Vocabulary::IPC::Text_File_Read),

	("Text_File_Save", Store::Foundation::Vocabulary::IPC::Text_File_Save),

	("Text_File_Write", Store::Foundation::Vocabulary::IPC::Text_File_Write),

	("Themes_Get_Color_Theme", Store::Foundation::Vocabulary::IPC::Themes_Get_Color_Theme),

	("Tree_Checkbox_Changed", Store::Foundation::Vocabulary::IPC::Tree_Checkbox_Changed),

	("Tree_Collapse_Element", Store::Foundation::Vocabulary::IPC::Tree_Collapse_Element),

	("Tree_Expand_Element", Store::Foundation::Vocabulary::IPC::Tree_Expand_Element),

	("Tree_Get_Children", Store::Foundation::Vocabulary::IPC::Tree_Get_Children),

	("Tree_Has_Resolve", Store::Foundation::Vocabulary::IPC::Tree_Has_Resolve),

	("Tree_Reveal", Store::Foundation::Vocabulary::IPC::Tree_Reveal),

	("Tree_Selection_Changed", Store::Foundation::Vocabulary::IPC::Tree_Selection_Changed),

	("Tree_Visibility_Changed", Store::Foundation::Vocabulary::IPC::Tree_Visibility_Changed),

	("Update_Apply_Update", Store::Foundation::Vocabulary::IPC::Update_Apply_Update),

	("Update_Check_For_Updates", Store::Foundation::Vocabulary::IPC::Update_Check_For_Updates),

	("Update_Download_Update", Store::Foundation::Vocabulary::IPC::Update_Download_Update),

	("Update_Is_Latest_Version", Store::Foundation::Vocabulary::IPC::Update_Is_Latest_Version),

	("Update_Quit_And_Install", Store::Foundation::Vocabulary::IPC::Update_Quit_And_Install),

	("URL_Open_External", Store::Foundation::Vocabulary::IPC::URL_Open_External),

	("URL_Register_External_URI_Opener", Store::Foundation::Vocabulary::IPC::URL_Register_External_URI_Opener),

	("Window_Get_Active_Window_Count", Store::Foundation::Vocabulary::IPC::Window_Get_Active_Window_Count),

	("Window_Reveal_Range", Store::Foundation::Vocabulary::IPC::Window_Reveal_Range),

	("Window_Set_Title", Store::Foundation::Vocabulary::IPC::Window_Set_Title),

	("Workbench_Get_Configuration", Store::Foundation::Vocabulary::IPC::Workbench_Get_Configuration),

	("Working_Copy_Get_All_Dirty", Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty),

	("Working_Copy_Get_Dirty_Count", Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count),

	("Working_Copy_Is_Dirty", Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty),

	("Working_Copy_Set_Dirty", Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty),

	("Workspace_Open_Text_Document", Store::Foundation::Vocabulary::IPC::Workspace_Open_Text_Document),

	("Workspaces_Add_Folder", Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder),

	("Workspaces_Add_Recently_Opened", Store::Foundation::Vocabulary::IPC::Workspaces_Add_Recently_Opened),

	("Workspaces_Add_Work_Space_Folders", Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders),

	("Workspaces_Clear_Recently_Opened", Store::Foundation::Vocabulary::IPC::Workspaces_Clear_Recently_Opened),

	("Workspaces_Create_Untitled_Workspace", Store::Foundation::Vocabulary::IPC::Workspaces_Create_Untitled_Workspace),

	("Workspaces_Delete_Untitled_Workspace", Store::Foundation::Vocabulary::IPC::Workspaces_Delete_Untitled_Workspace),

	("GitHub_Acquire_Anonymous_Client", Store::Foundation::Vocabulary::IPC::GitHub_Acquire_Anonymous_Client),

	("GitHub_Acquire_Client", Store::Foundation::Vocabulary::IPC::GitHub_Acquire_Client),

	("GitHub_Release_Client", Store::Foundation::Vocabulary::IPC::GitHub_Release_Client),

	("GitHub_Request", Store::Foundation::Vocabulary::IPC::GitHub_Request),

	("GitHub_Cancel_Request", Store::Foundation::Vocabulary::IPC::GitHub_Cancel_Request),

	("GitHub_Credentials_Resolve_Client", Store::Foundation::Vocabulary::IPC::GitHub_Credentials_Resolve_Client),

	("GitHub_Credentials_Get_Token", Store::Foundation::Vocabulary::IPC::GitHub_Credentials_Get_Token),

	("Local_Transcription_Get_Model_Status", Store::Foundation::Vocabulary::IPC::Local_Transcription_Get_Model_Status),

	("Local_Transcription_Import_Model", Store::Foundation::Vocabulary::IPC::Local_Transcription_Import_Model),

	("Local_Transcription_Start", Store::Foundation::Vocabulary::IPC::Local_Transcription_Start),

	("Local_Transcription_Push_Audio", Store::Foundation::Vocabulary::IPC::Local_Transcription_Push_Audio),

	("Local_Transcription_Stop", Store::Foundation::Vocabulary::IPC::Local_Transcription_Stop),

	("Local_Transcription_Cancel", Store::Foundation::Vocabulary::IPC::Local_Transcription_Cancel),

	("Language_Model_Endpoint_Describe", Store::Foundation::Vocabulary::IPC::Language_Model_Endpoint_Describe),

	("Language_Model_Endpoint_Complete", Store::Foundation::Vocabulary::IPC::Language_Model_Endpoint_Complete),
];
