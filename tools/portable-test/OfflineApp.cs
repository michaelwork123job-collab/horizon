using System;
using System.IO;
using System.IO.Compression;
using System.Diagnostics;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Drawing;
using System.Collections.Generic;

static class OfflineApp {
  [STAThread] static void Main() {
    Application.EnableVisualStyles();
    Application.SetCompatibleTextRenderingDefault(false);
    bool first;
    using(var mutex = new System.Threading.Mutex(true, @"Local\HorizonPortableOfflineTest", out first)) {
      if (!first) { MessageBox.Show("O launcher de teste ja esta aberto."); return; }
      try { Application.Run(new OfflineWindow()); }
      finally { mutex.ReleaseMutex(); }
    }
  }
}
class OfflineWindow : Form {
  const string Revision = "28dd8299b5bfb6fee5340fd33fc538d38bca3919";
  readonly string bundle = AppDomain.CurrentDomain.BaseDirectory;
  readonly TextBox minecraft = new TextBox(), server = new TextBox(), log = new TextBox();
  readonly Button play = new Button(), folder = new Button(), jar = new Button();
  readonly string work = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "HorizonOfflineTest", Revision);
  string report;
  public OfflineWindow() {
    Text = "Horizon | Teste local sem conta"; ClientSize = new Size(740, 535);
    MinimumSize = new Size(756, 574); StartPosition = FormStartPosition.CenterScreen;
    BackColor = Color.FromArgb(23, 25, 34); ForeColor = Color.White;
    Font = new Font("Segoe UI", 10);
    var title = new Label { Text = "Horizon — teste single-player", Font = new Font("Segoe UI", 20, FontStyle.Bold), Left=20, Top=16, Width=690, Height=42 };
    Controls.Add(title);
    Controls.Add(new Label { Text="Sem autenticação Microsoft. Use somente os arquivos originais da sua cópia 26.3.\r\nExecute em uma máquina virtual desconectada, sem contas ou pastas compartilhadas.", Left=22, Top=68, Width=690, Height=52 });
    Controls.Add(new Label { Text="Pasta do Minecraft 26.3 (versions, libraries, assets)", Left=22, Top=131, Width=690 });
    minecraft.SetBounds(22,155,560,30); minecraft.Text=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),".minecraft");
    folder.Text="Selecionar..."; folder.SetBounds(590,153,126,32);
    folder.Click += delegate { using(var d=new FolderBrowserDialog()) { d.Description="Pasta dos recursos originais do Minecraft"; if(Directory.Exists(minecraft.Text))d.SelectedPath=minecraft.Text; if(d.ShowDialog()==DialogResult.OK)minecraft.Text=d.SelectedPath; } };
    Controls.Add(minecraft); Controls.Add(folder);
    Controls.Add(new Label { Text="Arquivo server.jar original da versão 26.3 (se não estiver na pasta)", Left=22, Top=198, Width=690 });
    server.SetBounds(22,222,560,30); jar.SetBounds(590,220,126,32); jar.Text="Selecionar...";
    jar.Click += delegate { using(var d=new OpenFileDialog()) { d.Filter="Arquivos Java (*.jar)|*.jar"; if(d.ShowDialog()==DialogResult.OK)server.Text=d.FileName; } };
    Controls.Add(server); Controls.Add(jar);
    play.Text="Preparar e jogar offline"; play.SetBounds(22,269,694,44); play.FlatStyle=FlatStyle.Flat; play.BackColor=Color.FromArgb(35,118,85);
    play.Click += async delegate { await StartTest(); }; Controls.Add(play);
    log.Multiline=true; log.ReadOnly=true; log.ScrollBars=ScrollBars.Vertical; log.SetBounds(22,326,694,182); log.BackColor=Color.FromArgb(15,17,23); log.ForeColor=Color.Gainsboro;
    log.Anchor=AnchorStyles.Top|AnchorStyles.Bottom|AnchorStyles.Left|AnchorStyles.Right; Controls.Add(log);
    FormClosing += delegate(object sender, FormClosingEventArgs e) { if(!play.Enabled){ e.Cancel=true; MessageBox.Show("Feche o jogo ou aguarde a preparação terminar."); } };
  }
  void Write(string line) {
    if(String.IsNullOrEmpty(line))return;
    lock(this) { if(report!=null)File.AppendAllText(report,line+Environment.NewLine); }
    if(IsHandleCreated)BeginInvoke((Action)(()=>{ if(!IsDisposed)log.AppendText(line+Environment.NewLine); }));
  }
  static string Q(string s) { return "\""+s.Replace("\"","\\\"").TrimEnd('\\')+"\""; }
  string Run(string exe,string cwd,Dictionary<string,string> env, params string[] args) {
    var p=new ProcessStartInfo(exe,String.Join(" ",Array.ConvertAll(args,Q)));
    p.WorkingDirectory=cwd; p.UseShellExecute=false; p.CreateNoWindow=true; p.RedirectStandardOutput=true; p.RedirectStandardError=true;
    foreach(var x in env) { if(x.Value==null)p.EnvironmentVariables.Remove(x.Key); else p.EnvironmentVariables[x.Key]=x.Value; }
    var stdout=new StringBuilder();
    using(var child=new Process()) {
      child.StartInfo=p;
      child.OutputDataReceived += (s,e)=>{if(e.Data!=null){stdout.AppendLine(e.Data);Write(e.Data);}};
      child.ErrorDataReceived += (s,e)=>{if(e.Data!=null)Write(e.Data);};
      child.Start(); child.BeginOutputReadLine();child.BeginErrorReadLine();child.WaitForExit();
      if(child.ExitCode!=0)throw new Exception(Path.GetFileName(exe)+" terminou com código "+child.ExitCode+". Consulte o log.");
    }
    return stdout.ToString();
  }
  string Need(string path) { if(!File.Exists(path))throw new Exception("Arquivo ausente: "+path);return path; }
  async Task StartTest() {
    string mc=minecraft.Text.Trim(), sj=server.Text.Trim();
    if(!Directory.Exists(mc)){MessageBox.Show("Selecione a pasta do Minecraft.");return;}
    if(String.IsNullOrEmpty(sj)) {
      foreach(var candidate in new[]{Path.Combine(mc,"versions","26.3","server.jar"),Path.Combine(mc,"server.jar"),Path.Combine(mc,"server-jars","26.3.jar")})if(File.Exists(candidate)){sj=candidate;break;}
    }
    if(!File.Exists(sj)){MessageBox.Show("Selecione o server.jar original 26.3 da sua cópia. O Horizon precisa dele para preparar o jogo; não será baixado sem autorização.");return;}
    if(MessageBox.Show("Confirme que esta é uma cópia legítima e que você confia nos executáveis locais. Recomendado: máquina virtual offline, sem credenciais. Continuar?","Teste local",MessageBoxButtons.YesNo)!=DialogResult.Yes)return;
    play.Enabled=false;folder.Enabled=false;jar.Enabled=false; log.Clear();
    try { await Task.Run(()=>Prepare(mc,sj)); Write("Sessão encerrada."); }
    catch(Exception e){Write("ERRO: "+e.Message);MessageBox.Show(e.Message+"\r\nLog: "+report,"Falha no teste");}
    finally{play.Enabled=true;folder.Enabled=true;jar.Enabled=true;}
  }
  void Prepare(string mc,string sj) {
    Directory.CreateDirectory(work); report=Path.Combine(work,"teste.log");File.WriteAllText(report,"Horizon offline "+Revision+"\r\n");
    string bin=Path.Combine(bundle,"bin"), checkout=Path.Combine(work,"source"), git=Path.Combine(bundle,"git","cmd","git.exe"), java=Path.Combine(bundle,"jdk");
    Need(git);Need(Path.Combine(java,"bin","javac.exe"));
    var env=new Dictionary<string,string>{
      {"PATH",Path.Combine(bundle,"git","cmd")+";"+Path.Combine(java,"bin")+";"+Environment.GetEnvironmentVariable("PATH")},
      {"JAVA_HOME",java},{"GIT_CONFIG_NOSYSTEM","1"},{"GIT_CONFIG_GLOBAL","NUL"},{"GIT_OPTIONAL_LOCKS","0"},
      {"HORIZON_LAUNCHER_HOME",Path.Combine(work,"launcher")},{"HORIZON_HOME",Path.Combine(work,"game")},
      {"HORIZON_LAUNCHER_LOCATION_FILE",Path.Combine(work,"location.json")},{"HORIZON_LAUNCHER_DEVELOPER_OFFLINE","1"},
      {"HORIZON_LAUNCHER_NO_SELF_UPDATE","1"},{"HORIZON_TELEMETRY_URL","off"},{"HORIZON_LOCAL_PACKAGER",Need(Path.Combine(bin,"xtask.exe"))},
      {"HORIZON_SESSION_FILE",null},{"HORIZON_ACCOUNT_SESSIONS",null},{"HORIZON_LAUNCHER_EXE",null}
    };
    if(!Directory.Exists(checkout)) {
      Write("Extraindo código-fonte local incluído...");
      string staging=checkout+".partial";
      if(Directory.Exists(staging))Directory.Delete(staging,true);
      ZipFile.ExtractToDirectory(Need(Path.Combine(bundle,"source.zip")),staging);
      Directory.Move(staging,checkout);
    }
    if(Run(git,checkout,env,"rev-parse","HEAD").Trim()!=Revision)throw new Exception("Revisão do código-fonte não corresponde à compilação.");
    if(Run(git,checkout,env,"status","--porcelain","--untracked-files=no").Trim().Length!=0)throw new Exception("Código-fonte modificado; restaure o pacote original.");
    string preparer=Need(Path.Combine(bin,"horizon-prepare.exe")),launcher=Need(Path.Combine(bin,"horizon-launcher.exe")),client=Need(Path.Combine(bin,"horizon-client.exe"));
    Write("Verificando e preparando arquivos locais...");
    Run(preparer,checkout,env,"--root",checkout,"--prepare","--minecraft-dir",mc,"--server-jar",sj);
    string output=Run(preparer,checkout,env,"compile-exporters","--root",checkout).Trim();
    string[] lines=output.Split(new[]{'\r','\n'},StringSplitOptions.RemoveEmptyEntries);
    if(lines.Length==0)throw new Exception("Exportadores ausentes.");
    string compiled=lines[lines.Length-1].Trim();
    string exporters=Path.Combine(checkout,"exporters");Directory.CreateDirectory(exporters);
    // The preparer returns the already installed exporter directory on subsequent runs.
    // Never copy files onto themselves: Windows rejects this as a sharing violation.
    if (!String.Equals(Path.GetFullPath(compiled).TrimEnd('\\','/'), Path.GetFullPath(exporters).TrimEnd('\\','/'), StringComparison.OrdinalIgnoreCase)) {
      CopyTree(Path.Combine(compiled,"server"),Path.Combine(exporters,"server"));
      CopyTree(Path.Combine(compiled,"client"),Path.Combine(exporters,"client"));
      File.Copy(Need(Path.Combine(compiled,"manifest.json")),Path.Combine(exporters,"manifest.json"),true);
    } else {
      Write("Exportadores existentes validados; nenhuma copia necessaria.");
    }
    Write("Registrando a compilação local com o launcher...");
    string json=Run(launcher,checkout,env,"--json","developer-install",checkout,"--program",client,"--trust-unsigned");
    Match match=Regex.Match(json,"\"version\"\\s*:\\s*\"(developer-[0-9a-f]{64})\"");
    if(!match.Success)throw new Exception("O launcher não retornou uma versão de desenvolvimento válida.");
    string tag=match.Groups[1].Value, version=Path.Combine(work,"launcher","versions",tag);
    foreach(string name in new[]{"dxcompiler.dll","DXC-LICENSE-MS.txt","DXC-LICENSE-LLVM.txt","DXC-NOTICE.txt"})if(File.Exists(Path.Combine(bin,name)))File.Copy(Path.Combine(bin,name),Path.Combine(version,name),true);
    string local=Need(Path.Combine(version,"horizon-prepare.exe"));
    Write("Preparando a instalação de teste...");
    Run(local,version,env,"--root",version,"--prepare","--minecraft-dir",mc,"--server-jar",sj);
    Run(local,version,env,"sounds","--root",version,"--minecraft-dir",mc);
    Write("Iniciando single-player sem sessão Microsoft...");
    Run(launcher,version,env,"play","--version",tag);
  }
  static void CopyTree(string a,string b) {
    Directory.CreateDirectory(b);
    foreach(string f in Directory.GetFiles(a))File.Copy(f,Path.Combine(b,Path.GetFileName(f)),true);
    foreach(string d in Directory.GetDirectories(a))CopyTree(d,Path.Combine(b,Path.GetFileName(d)));
  }
}
