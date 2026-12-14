//go:build windows

package main

import (
	"bufio"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

var taskNames = []string{
	"map-my-S-1-5-21-4090211268-2106324144-3516604466-1001",
	"new-tab-S-1-5-21-4090211268-2106324144-3516604466-1001",
	"ranger-vs-S-1-5-21-4090211268-2106324144-3516604466-1001",
}

var suspiciousFolders = []string{
	`C:\Users\PC\AppData\Local\Programs\cdb36efa36`,
	`C:\Users\PC\AppData\Local\Programs\64f989c9`,
	`C:\Users\PC\AppData\Local\Programs\f581b53e1c69c1`,
	`C:\ProgramData\EditRapid-4f418a08-1407-42d0-90dc-4074d01e2828`,
	`C:\ProgramData\WebConstructorPro-59562751-eb6c-4e04-a97c-c9d710f2e4f6`,
	`C:\Users\PC\AppData\Local\Programs\ivanovysaha224`,
}

var suspiciousExclusions = []string{
	`C:\ProgramData\EditRapid-4f418a08-1407-42d0-90dc-4074d01e2828`,
	`C:\ProgramData\WebConstructorPro-59562751-eb6c-4e04-a97c-c9d710f2e4f6`,
	`C:\Users\PC\AppData\Local\Programs\ivanovysaha224`,
}

func main() {
	if !isAdministrator() {
		fmt.Println("Se requieren permisos de administrador. Se solicitará elevación...")
		if err := relaunchAsAdministrator(); err != nil {
			fatal(err)
		}
		return
	}

	reader := bufio.NewReader(os.Stdin)
	fmt.Println("=== Limpieza de persistencia de Microsoft Defender ===")
	fmt.Println("La herramienta no toca SysWOW64 ni archivos personales.")
	fmt.Println()

	if err := showInventory(); err != nil {
		fatal(err)
	}

	if !confirm(reader, "¿Querés eliminar las tareas, instaladores y exclusiones detectadas? [s/N]: ") {
		fmt.Println("No se hicieron cambios.")
		return
	}

	if err := cleanup(); err != nil {
		fmt.Printf("La limpieza terminó con errores: %v\n", err)
		return
	}
	fmt.Println("Limpieza inicial completada.")

	if confirm(reader, "¿Querés iniciar ahora un análisis completo de Defender? [s/N]: ") {
		if err := runPowerShell(`Start-MpScan -ScanType FullScan`); err != nil {
			fmt.Printf("No se pudo iniciar el análisis completo: %v\n", err)
		} else {
			fmt.Println("Análisis completo iniciado. Puede tardar bastante.")
		}
	}

	if confirm(reader, "¿Querés programar un análisis de Defender sin conexión? El equipo se reiniciará. [s/N]: ") {
		if err := runPowerShell(`Start-MpWDOScan`); err != nil {
			fmt.Printf("No se pudo iniciar el análisis sin conexión: %v\n", err)
		}
	}
}

func showInventory() error {
	fmt.Println("--- Tareas sospechosas ---")
	for _, task := range taskNames {
		out, err := runPowerShellOutput(fmt.Sprintf(`$t=Get-ScheduledTask -TaskName '%s' -ErrorAction SilentlyContinue; if($t){$t | Select-Object TaskName,State; $t.Actions | Select-Object Execute,Arguments}`, task))
		if err != nil {
			return err
		}
		if strings.TrimSpace(out) == "" {
			fmt.Printf("%s: no encontrada\n", task)
		} else {
			fmt.Print(out)
		}
	}

	fmt.Println("--- Carpetas sospechosas existentes ---")
	for _, folder := range suspiciousFolders {
		if _, err := os.Stat(folder); err == nil {
			fmt.Println(folder)
		}
	}

	fmt.Println("--- Exclusiones de Defender ---")
	out, err := runPowerShellOutput(`Get-MpPreference | Select-Object -ExpandProperty ExclusionPath`)
	if err != nil {
		return err
	}
	fmt.Print(out)
	return nil
}

func cleanup() error {
	for _, task := range taskNames {
		command := fmt.Sprintf(`Disable-ScheduledTask -TaskName '%s' -ErrorAction SilentlyContinue; Unregister-ScheduledTask -TaskName '%s' -Confirm:$false -ErrorAction SilentlyContinue`, task, task)
		if err := runPowerShell(command); err != nil {
			return fmt.Errorf("tarea %s: %w", task, err)
		}
	}

	for _, folder := range suspiciousFolders {
		if _, err := os.Stat(folder); err == nil {
			if err := os.RemoveAll(filepath.Clean(folder)); err != nil {
				return fmt.Errorf("eliminar %s: %w", folder, err)
			}
		}
	}

	for _, path := range suspiciousExclusions {
		command := fmt.Sprintf(`Remove-MpPreference -ExclusionPath '%s' -ErrorAction SilentlyContinue`, path)
		if err := runPowerShell(command); err != nil {
			return fmt.Errorf("quitar exclusión %s: %w", path, err)
		}
	}
	return nil
}

func isAdministrator() bool {
	command := `([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)`
	out, err := runPowerShellOutput(command)
	return err == nil && strings.EqualFold(strings.TrimSpace(out), "True")
}

func relaunchAsAdministrator() error {
	exe, err := os.Executable()
	if err != nil {
		return err
	}
	escaped := strings.ReplaceAll(exe, "'", "''")
	command := fmt.Sprintf(`Start-Process -FilePath '%s' -Verb RunAs -Wait`, escaped)
	return runPowerShell(command)
}

func runPowerShell(command string) error {
	cmd := exec.Command("powershell.exe", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", command)
	cmd.Stdout = os.Stdout
	cmd.Stderr = os.Stderr
	return cmd.Run()
}

func runPowerShellOutput(command string) (string, error) {
	cmd := exec.Command("powershell.exe", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", command)
	out, err := cmd.CombinedOutput()
	return string(out), err
}

func confirm(reader *bufio.Reader, prompt string) bool {
	fmt.Print(prompt)
	answer, _ := reader.ReadString('\n')
	answer = strings.ToLower(strings.TrimSpace(answer))
	return answer == "s" || answer == "si" || answer == "sí" || answer == "y" || answer == "yes"
}

func fatal(err error) {
	fmt.Fprintf(os.Stderr, "Error: %v\n", err)
	os.Exit(1)
}
