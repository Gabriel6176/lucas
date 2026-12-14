# boot_start.spec
# Especificación técnica: monitor de persistencia y respuesta en Windows
# Versión: 1.0

[project]
name = boot_start
platform = Windows 10/11
purpose = Monitorear mecanismos de persistencia durante el arranque, identificar el creador de una tarea o entrada que reaparece y aplicar una estrategia de contención y eliminación auditable.
mode = audit-first
privileges = Administrador requerido para inspección completa; SYSTEM recomendado para ejecución al arranque.

[safety]
# No eliminar automáticamente archivos desconocidos ni componentes de Windows.
default_action = collect-evidence
automatic_deletion = disabled-by-default
require_confirmation_for_delete = true
quarantine_before_delete = true
preserve_logs = true
preserve_hashes = true
preserve_original_path = true

[targets]
# Objetivo inicial detectado en el equipo.
scheduled_task_prefix = \\SoftLanding\\
scheduled_task_example = \\SoftLanding\\S-1-5-21-...\\SoftLandingCreativeManagementTask

# Indicadores registrados durante la investigación previa.
known_task_patterns = map-my-*,new-tab-*,ranger-vs-*
known_processes_to_investigate = sort.exe
process_classification = unknown-until-path-hash-parent-and-signature-are-collected

known_exclusion_paths =
  C:\\ProgramData\\EditRapid-4f418a08-1407-42d0-90dc-4074d01e2828
  C:\\ProgramData\\WebConstructorPro-59562751-eb6c-4e04-a97c-c9d710f2e4f6
  C:\\Users\\PC\\AppData\\Local\\Programs\\ivanovysaha224
known_legitimate_path_not_to_delete = C:\\WINDOWS\\SysWOW64

known_installer_paths =
  C:\\Users\\PC\\AppData\\Local\\Programs\\cdb36efa36\\2aecaa0da7.msi
  C:\\Users\\PC\\AppData\\Local\\Programs\\64f989c9\\f129c8a293.msi
  C:\\Users\\PC\\AppData\\Local\\Programs\\f581b53e1c69c1\\02e11b5177.msi

known_installer_facts = 540672-bytes, unsigned-at-time-of-investigation

# Otros mecanismos que deben vigilarse.
scheduled_tasks = true
services = true
run_keys = true
startup_folders = true
wmi_event_subscriptions = true
winlogon_and_shell = true
browser_extensions = optional
drivers = optional

[scheduled_tasks]
# Enumerar tareas por prefijo, incluidas subcarpetas y tareas COM Handler.
enumerate = Get-ScheduledTask | Where-Object { $_.TaskPath -like "\\SoftLanding\\*" }
capture = TaskName,TaskPath,State,Author,Description,Principal,Triggers,Actions,Date,URI
export_xml = true
capture_com_handler = true
capture_taskcache = true
delete_scope = only tasks whose TaskPath starts with \\SoftLanding\\

[startup_inventory]
locations =
  HKCU:\Software\Microsoft\Windows\CurrentVersion\Run
  HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce
  HKLM:\Software\Microsoft\Windows\CurrentVersion\Run
  HKLM:\Software\Microsoft\Windows\CurrentVersion\RunOnce
  HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run
  %APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup
  %ProgramData%\Microsoft\Windows\Start Menu\Programs\StartUp
capture = path,value,command,publisher,signature,sha256,last_write_time

[process_monitoring]
# Registrar procesos antes y después del arranque para atribuir la persistencia.
capture_process_start = true
capture_process_exit = true
capture_parent_pid = true
capture_command_line = true
capture_image_path = true
capture_user = true
capture_integrity_level = true
capture_sha256 = true
capture_signature = true
poll_interval_seconds = 2
priority_processes = sort.exe
priority_process_fields = full_path,parent_pid,command_line,user,integrity_level,sha256,publisher,signature,network_connections,children

[event_correlation]
# Ventana temporal usada para encontrar quién recrea la tarea.
correlation_window_seconds = 120
events =
  scheduled_task_created
  scheduled_task_registered
  scheduled_task_deleted
  process_created
  file_created
  file_modified
  registry_value_created
  service_created
  wmi_subscription_created

correlate_by = timestamp,process_id,parent_process_id,user,path,sha256
high_value_evidence =
  Microsoft-Windows-TaskScheduler/Operational
  Microsoft-Windows-Security-Auditing/4688
  Microsoft-Windows-PowerShell/Operational
  Microsoft-Windows-WMI-Activity/Operational
  Microsoft-Windows-Sysmon/Operational

[baseline]
# Crear una fotografía inicial antes de eliminar cualquier cosa.
baseline_required = true
baseline_file = %ProgramData%\boot_start\baseline.json
baseline_fields = path,task_xml,registry_value,command_line,sha256,publisher,signature,owner,acl
detect_changes = true
alert_on_reappearance = true

[response]
stages = observe,contain,quarantine,delete,verify

observe =
  collect_inventory
  export_task_xml
  collect_event_logs
  hash_referenced_files
  record_signed_publisher
  snapshot_defender_exclusions
  correlate_known_task_patterns
  inspect_sort_exe_without_deleting

contain =
  disable_suspicious_task
  stop_related_process_if_confirmed_malicious
  isolate_network_optional
  do_not_kill_system_processes_automatically

quarantine =
  move_only_confirmed_non_system_files
  destination = %ProgramData%\boot_start\quarantine
  write_manifest = true
  preserve_acl_and_hash = true

delete =
  require_explicit_approval = true
  delete_softlanding_tasks_after_evidence = true
  delete_known_persistent_task_patterns_after_evidence = true
  remove_only_known_suspicious_defender_exclusions = true
  never_remove_C:\\WINDOWS\\SysWOW64_as_exclusion_by_path_name_only = true
  delete_related_registry_entries_only_if_attributed = true
  delete_files_only_if_unsigned_or_confirmed_malicious = true
  never_delete_by_name_alone = true

verify =
  reboot_or_logoff = optional
  rescan_tasks = true
  compare_against_baseline = true
  report_recreated_items = true

[logging]
directory = %ProgramData%\boot_start\logs
format = JSONL
files =
  inventory.jsonl
  process-events.jsonl
  persistence-events.jsonl
  response.jsonl
  errors.log
  defender-exclusions.jsonl
  known-indicators.jsonl
retention_days = 30
rotate_mb = 50
include_timestamp_utc = true
include_timestamp_local = true

[startup_registration]
# El propio monitor debe arrancar con privilegios elevados.
recommended_method = Task Scheduler
task_name = boot_start_monitor
trigger = At system startup
run_as = SYSTEM
run_with_highest_privileges = true
restart_on_failure = true
restart_delay_seconds = 30
network_required = false

[cli]
commands =
  boot_start.exe inventory
  boot_start.exe monitor
  boot_start.exe report
  boot_start.exe contain --task-prefix "\\SoftLanding\\"
  boot_start.exe quarantine --evidence <evidence-id>
  boot_start.exe delete --evidence <evidence-id> --confirm
  boot_start.exe verify

[exit_codes]
0 = success
10 = suspicious persistence detected
20 = action requires confirmation
30 = insufficient privileges
40 = evidence collection failed
50 = item recreated after remediation

[acceptance_tests]
test_1 = Enumerates nested tasks under \\SoftLanding\\, not only the root folder.
test_2 = Exports XML and captures COM Handler data before deletion.
test_3 = Records the process and event evidence associated with task recreation.
test_4 = Does not delete a file solely because its name contains SoftLanding.
test_5 = Can disable and later restore a task from the evidence manifest.
test_6 = Detects if SoftLanding tasks reappear after reboot or logon.
test_7 = Produces a report with timeline, hashes, signatures, paths and confidence.
test_8 = Fails safely when not running elevated.

[implementation_notes]
recommended_stack = PowerShell 7 or Python with pywin32/WMI; Sysmon optional
minimum_artifacts = Task Scheduler XML, TaskCache metadata, event logs, process command lines, file hashes, registry snapshots
important = A boot monitor is a detection and response layer; it does not replace malware removal or an offline Defender scan.
