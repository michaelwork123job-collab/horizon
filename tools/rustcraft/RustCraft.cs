using System;
using System.IO;
using System.IO.Compression;
using System.Diagnostics;
using System.Drawing;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Web.Script.Serialization;
using System.Security.Cryptography;

static class RustCraft {
    internal const string Rev="28dd8299b5bfb6fee5340fd33fc538d38bca3919";
    internal static string Local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    internal static string Old=Path.Combine(Local,"HorizonOfflineTest",Rev);
    internal static string Base=AppDomain.CurrentDomain.BaseDirectory;
    internal static string Data=Path.Combine(Local,"RustCraft");
    internal const string ServerSha="33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c";
    internal static bool ValidServer(string f){
        try{if(!File.Exists(f))return false;using(var h=SHA1.Create())using(var s=File.OpenRead(f))return BitConverter.ToString(h.ComputeHash(s)).Replace("-","").Equals(ServerSha,StringComparison.OrdinalIgnoreCase);}catch{return false;}
    }
    internal static string FindServer(string chosen,string mc){
        string target=Path.Combine(Data,"jars","26.3","server.jar");
        if(ValidServer(target))return target;
        var candidates=new List<string>{chosen,Path.Combine(Base,"server.jar"),Path.Combine(Base,"server (1).jar"),Path.Combine(mc,"versions","26.3","server.jar"),Path.Combine(mc,"server.jar")};
        string downloads=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),"Downloads");
        try{if(Directory.Exists(downloads))candidates.AddRange(Directory.GetFiles(downloads,"server*.jar",SearchOption.TopDirectoryOnly));}catch{}
        foreach(var f in candidates){if(String.IsNullOrWhiteSpace(f)||!ValidServer(f))continue;Directory.CreateDirectory(Path.GetDirectoryName(target));string tmp=target+".partial";File.Copy(f,tmp,true);if(!ValidServer(tmp)){File.Delete(tmp);continue;}if(File.Exists(target))File.Replace(tmp,target,null);else File.Move(tmp,target);return target;}
        return "";
    }
    [STAThread] static int Main(string[] args) {
        if(args.Length==1 && args[0]=="--self-test")return SelfTest();
        if(args.Length==1 && args[0]=="--layout-test"){Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);using(var w=new MainWindow())return w.TestLayout();}
        if(args.Length==2 && args[0]=="--check-engine"){try{var a=Runner.Api(Path.GetFullPath(args[1]),Path.GetTempPath());return a["minecraft"].ToString()=="26.3" && Runner.Has(a,"--developer-single-player") ? 0:9;}catch{return 10;}}
        Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
        bool first;using(var m=new Mutex(true,@"Local\RustCraftOffline",out first)){
            if(!first){MessageBox.Show("RustCraft ja esta aberto.");return 1;}
            try{Application.Run(new MainWindow());}finally{m.ReleaseMutex();}
        }return 0;
    }
    static int SelfTest(){
        string t=Path.Combine(Path.GetTempPath(),"rustcraft-test-"+Guid.NewGuid().ToString("N"));Directory.CreateDirectory(t);
        try{
            string p=Path.Combine(t,"sample.hmod");
            using(var z=ZipFile.Open(p,ZipArchiveMode.Create)){using(var w=new StreamWriter(z.CreateEntry("horizon-mod.toml").Open()))w.Write("id = \"example\"\nname = \"Example\"\nversion = \"1\"\napi = \"0.2\"\ncapabilities = [\"registries\"]\n");}
            if(Mod.Read(p).Id!="example")return 2;
            string cfg=Path.Combine(t,"horizon-mods.txt");Mod.Toggle(cfg,"example",true);
            if(!Mod.Enabled(cfg,"example"))return 3;
            Mod.Toggle(cfg,"example",false);if(Mod.Enabled(cfg,"example"))return 4;
            string bad=Path.Combine(t,"bad.hmod");using(var z=ZipFile.Open(bad,ZipArchiveMode.Create)){z.CreateEntry("../outside");}
            try{Mod.Read(bad);return 5;}catch(InvalidDataException){}
            if(!Runner.Quote(@"C:\a b\").EndsWith("\\\\\""))return 6;
            return 0;
        }catch{return 7;}finally{Directory.Delete(t,true);}
    }
}
class Mod {
    public string Id,Name,Version,Api,Kind,Pathname;
    static string Field(string t,string key){var m=Regex.Match(t,"(?m)^\\s*"+Regex.Escape(key)+"\\s*=\\s*\"([^\"\\r\\n]+)\"\\s*(?:#.*)?$");return m.Success?m.Groups[1].Value:"";}
    public static Mod Read(string path){
        using(var z=ZipFile.OpenRead(path)){
            var names=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            long total=0;
            foreach(var e in z.Entries){
                string n=e.FullName.TrimEnd('/');
                if(n.Length==0||n.StartsWith("/")||n.Contains("\\")||n.Contains(":")||n.Split('/').Any(x=>x==".."||x=="."||x=="")||!names.Add(n))throw new InvalidDataException("Caminho inseguro ou duplicado no pacote.");
                var attr=typeof(ZipArchiveEntry).GetProperty("ExternalAttributes"); if(attr!=null && (((int)attr.GetValue(e,null)>>16)&0xf000)==0xa000)throw new InvalidDataException("Links simbolicos nao sao aceitos.");
                total+=e.Length;if(total>1073741824L||z.Entries.Count>50000)throw new InvalidDataException("Pacote excede o limite local.");
                if(Regex.IsMatch(n,@"\.(exe|dll|bat|cmd|ps1|com|scr|so|dylib|msi)$",RegexOptions.IgnoreCase))throw new InvalidDataException("Executavel externo nao permitido.");
            }
            var manifest=z.GetEntry("horizon-mod.toml");if(manifest==null||manifest.Length>131072)throw new InvalidDataException("Manifesto horizon-mod.toml ausente ou invalido.");
            string t;using(var reader=new StreamReader(manifest.Open()))t=reader.ReadToEnd();
            string head=Regex.Split(t,@"(?m)^\s*\[",RegexOptions.None)[0];
            string id=Field(head,"id"), api=Field(head,"api");
            if(!Regex.IsMatch(id,@"^[a-z0-9_]{1,64}$")||api=="")throw new InvalidDataException("Manifesto deve declarar id e api.");
            bool native=Regex.IsMatch(t,@"(?m)^\s*\[native\]")||z.GetEntry("Cargo.toml")!=null && z.GetEntry("mod.wasm")==null;
            bool wasm=Regex.IsMatch(t,@"(?m)^\s*\[wasm\]")||z.GetEntry("mod.wasm")!=null;
            return new Mod{Id=id,Name=Field(head,"name"),Version=Field(head,"version"),Api=api,Kind=native?"Nativo Rust":wasm?"WebAssembly":"Conteudo",Pathname=path};
        }
    }
    public static bool Enabled(string cfg,string id){return File.Exists(cfg)&&File.ReadAllLines(cfg).Any(l=>l.Trim()=="mod."+id+":true");}
    public static void Toggle(string cfg,string id,bool on){
        var lines=File.Exists(cfg)?File.ReadAllLines(cfg).ToList():new List<string>();
        lines.RemoveAll(l=>l.TrimStart().StartsWith("mod."+id+":",StringComparison.Ordinal));
        lines.Add("mod."+id+":"+(on?"true":"false"));
        Directory.CreateDirectory(Path.GetDirectoryName(cfg));
        string tmp=cfg+".rustcraft.tmp";File.WriteAllLines(tmp,lines,new UTF8Encoding(false));
        if(File.Exists(cfg))File.Replace(tmp,cfg,cfg+".rustcraft.bak");else File.Move(tmp,cfg);
    }
}
class Runner {
    public static string Quote(string s){
        var b=new StringBuilder("\"");int sl=0;
        foreach(char ch in s){if(ch=='\\'){sl++;continue;}if(ch=='"'){b.Append('\\',sl*2+1);b.Append(ch);}else{b.Append('\\',sl);b.Append(ch);}sl=0;}b.Append('\\',sl*2);b.Append('"');return b.ToString();
    }
    public static string Exec(string exe,string cwd,string home,string java,Action<string> output,params string[] args){
        var p=new ProcessStartInfo(exe,String.Join(" ",args.Select(Quote)));
        p.WorkingDirectory=cwd;p.UseShellExecute=false;p.CreateNoWindow=true;p.RedirectStandardOutput=true;p.RedirectStandardError=true;
        foreach(string key in new[]{"HORIZON_SESSION_FILE","HORIZON_ACCOUNT_SESSIONS","HORIZON_LAUNCHER_EXE","HORIZON_SUPERVISED","HORIZON_RUN_LEASE"})p.EnvironmentVariables.Remove(key);
        p.EnvironmentVariables["HORIZON_HOME"]=home;p.EnvironmentVariables["HORIZON_TELEMETRY_URL"]="off";
        p.EnvironmentVariables["HORIZON_LAUNCHER_DEVELOPER_OFFLINE"]="1";
        if(Directory.Exists(java)){p.EnvironmentVariables["JAVA_HOME"]=java;p.EnvironmentVariables["PATH"]=Path.Combine(java,"bin")+";"+p.EnvironmentVariables["PATH"];}
        var result=new StringBuilder();
        using(var proc=new Process()){proc.StartInfo=p;proc.OutputDataReceived+=(s,e)=>{if(e.Data!=null){result.AppendLine(e.Data);if(output!=null)output(e.Data);}};proc.ErrorDataReceived+=(s,e)=>{if(e.Data!=null&&output!=null)output(e.Data);};proc.Start();proc.BeginOutputReadLine();proc.BeginErrorReadLine();proc.WaitForExit();if(proc.ExitCode!=0)throw new Exception(Path.GetFileName(exe)+" saiu com codigo "+proc.ExitCode+". Consulte Diagnostico.");}
        return result.ToString();
    }
    public static Dictionary<string,object> Api(string exe,string home){return new JavaScriptSerializer().Deserialize<Dictionary<string,object>>(Exec(exe,Path.GetDirectoryName(exe),home,"",null,"--launch-api"));}
    public static bool Has(Dictionary<string,object> api,string flag){
        var opts=(System.Collections.IEnumerable)api["options"];return opts.Cast<Dictionary<string,object>>().Any(x=>x["name"].ToString()==flag);
    }
}
class MainWindow:Form{
    Color bg=Color.FromArgb(16,21,28), panel=Color.FromArgb(27,35,45), accent=Color.FromArgb(47,153,106);
    ComboBox version=new ComboBox();Label status=new Label();TextBox engine=new TextBox(),minecraft=new TextBox(),server=new TextBox(),java=new TextBox(),log=new TextBox();Button play=new Button();TabControl tabs=new TabControl();ListView mods=new ListView();List<Mod> entries=new List<Mod>();bool busy=false;string logfile;
    string Version{get{return version.SelectedIndex==1?"1.8.1":"26.3";}}
    string Home{get{return Version=="26.3"&&Directory.Exists(Path.Combine(RustCraft.Old,"game"))?Path.Combine(RustCraft.Old,"game"):Path.Combine(RustCraft.Data,"instances",Version);}}
    string Cfg{get{return Path.Combine(Home,"horizon-mods.txt");}}
    string ModDir{get{return Path.Combine(Home,"horizon-mods");}}
    string Profile{get{return Path.Combine(RustCraft.Data,"profiles",Version+".txt");}}
    Label heroTitle=new Label(), heroInfo=new Label(), serverState=new Label();
    TableLayoutPanel settingsGrid;
    int previousVersion=-1;
    public MainWindow(){
        Text="RustCraft  |  Launcher";ClientSize=new Size(1050,700);MinimumSize=new Size(780,600);StartPosition=FormStartPosition.CenterScreen;BackColor=bg;ForeColor=Color.White;Font=new Font("Segoe UI",10);AutoScaleMode=AutoScaleMode.Dpi;
        Directory.CreateDirectory(RustCraft.Data);logfile=Path.Combine(RustCraft.Data,"launcher.log");
        var layout=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=1,RowCount=3,Padding=new Padding(20),BackColor=bg};
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute,103));layout.RowStyles.Add(new RowStyle(SizeType.Percent,100));layout.RowStyles.Add(new RowStyle(SizeType.Absolute,70));Controls.Add(layout);
        var header=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=2,RowCount=2,Margin=new Padding(0,0,0,12)};
        header.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,63));header.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,37));header.RowStyles.Add(new RowStyle(SizeType.Percent,63));header.RowStyles.Add(new RowStyle(SizeType.Percent,37));
        header.Controls.Add(new Label{Text="RUSTCRAFT",Font=new Font("Segoe UI",28,FontStyle.Bold),ForeColor=Color.FromArgb(110,220,163),Dock=DockStyle.Fill,TextAlign=ContentAlignment.MiddleLeft},0,0);
        header.Controls.Add(new Label{Text="MOTOR NATIVO  /  SINGLE-PLAYER",ForeColor=Color.Silver,Dock=DockStyle.Fill,TextAlign=ContentAlignment.MiddleLeft},0,1);
        version.DropDownStyle=ComboBoxStyle.DropDownList;version.Items.AddRange(new object[]{"26.3  |  Atual","1.8.1  |  Clássico (porte pendente)"});version.Dock=DockStyle.Fill;version.BackColor=panel;version.ForeColor=Color.White;version.FlatStyle=FlatStyle.Flat;header.Controls.Add(version,1,0);
        status.Dock=DockStyle.Fill;status.TextAlign=ContentAlignment.MiddleLeft;header.Controls.Add(status,1,1);layout.Controls.Add(header,0,0);
        tabs.Dock=DockStyle.Fill;tabs.Margin=new Padding(0);tabs.DrawMode=TabDrawMode.OwnerDrawFixed;tabs.SizeMode=TabSizeMode.Fixed;tabs.ItemSize=new Size(136,36);tabs.DrawItem+=(s,e)=>{var rect=tabs.GetTabRect(e.Index);bool active=tabs.SelectedIndex==e.Index;using(var brush=new SolidBrush(active?panel:bg))e.Graphics.FillRectangle(brush,rect);using(var brush=new SolidBrush(active?accent:Color.Silver))e.Graphics.DrawString(tabs.TabPages[e.Index].Text,Font,brush,new RectangleF(rect.X+10,rect.Y+8,rect.Width-12,rect.Height-8));if(active)using(var pen=new Pen(accent,3))e.Graphics.DrawLine(pen,rect.Left,rect.Bottom-2,rect.Right,rect.Bottom-2);};
        layout.Controls.Add(tabs,0,1);
        var home=Page("Início");
        var hero=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=1,RowCount=5,Padding=new Padding(26),BackColor=panel};
        hero.RowStyles.Add(new RowStyle(SizeType.Absolute,34));hero.RowStyles.Add(new RowStyle(SizeType.Absolute,68));hero.RowStyles.Add(new RowStyle(SizeType.Absolute,65));hero.RowStyles.Add(new RowStyle(SizeType.Absolute,45));hero.RowStyles.Add(new RowStyle(SizeType.Percent,100));home.Controls.Add(hero);
        hero.Controls.Add(new Label{Text="BIBLIOTECA  /  MINECRAFT",ForeColor=Color.FromArgb(130,200,170),Dock=DockStyle.Fill},0,0);
        heroTitle.Font=new Font("Segoe UI",30,FontStyle.Bold);heroTitle.Dock=DockStyle.Fill;hero.Controls.Add(heroTitle,0,1);
        heroInfo.ForeColor=Color.Gainsboro;heroInfo.Dock=DockStyle.Fill;hero.Controls.Add(heroInfo,0,2);
        serverState.ForeColor=Color.Silver;serverState.Dock=DockStyle.Fill;hero.Controls.Add(serverState,0,3);
        var quick=new FlowLayoutPanel{Dock=DockStyle.Fill,FlowDirection=FlowDirection.LeftToRight,WrapContents=true};hero.Controls.Add(quick,0,4);
        ActionButton(quick,"Gerenciar mods",165,()=>tabs.SelectedIndex=1);ActionButton(quick,"Configurar instalação",190,()=>tabs.SelectedIndex=3);ActionButton(quick,"Abrir mundos",145,()=>OpenDir(Path.Combine(Home,"saves")));
        var mp=Page("Mods locais");var modLayout=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=1,RowCount=3,Padding=new Padding(14)};modLayout.RowStyles.Add(new RowStyle(SizeType.Absolute,48));modLayout.RowStyles.Add(new RowStyle(SizeType.Percent,100));modLayout.RowStyles.Add(new RowStyle(SizeType.Absolute,90));mp.Controls.Add(modLayout);
        modLayout.Controls.Add(new Label{Text="Instale arquivos .hmod de qualquer autor confiável. Não é necessário catálogo.",Dock=DockStyle.Fill,ForeColor=Color.Silver},0,0);
        mods.View=View.Details;mods.FullRowSelect=true;mods.MultiSelect=false;mods.HideSelection=false;mods.Dock=DockStyle.Fill;mods.BackColor=bg;mods.ForeColor=Color.Gainsboro;mods.BorderStyle=BorderStyle.None;mods.Columns.Add("Mod",240);mods.Columns.Add("Versão",100);mods.Columns.Add("Tipo",155);mods.Columns.Add("Estado",200);modLayout.Controls.Add(mods,0,1);
        mods.Resize+=(s,e)=>{int w=Math.Max(400,mods.ClientSize.Width-22);mods.Columns[0].Width=w*38/100;mods.Columns[1].Width=w*15/100;mods.Columns[2].Width=w*21/100;mods.Columns[3].Width=w*26/100;};
        var modActions=new FlowLayoutPanel{Dock=DockStyle.Fill,WrapContents=true,Padding=new Padding(0,9,0,0)};modLayout.Controls.Add(modActions,0,2);
        ActionButton(modActions,"Importar .hmod",145,()=>InstallMod());ActionButton(modActions,"Ativar / desativar",150,()=>ToggleMod());ActionButton(modActions,"Remover",105,()=>RemoveMod());ActionButton(modActions,"Abrir pasta",115,()=>OpenDir(ModDir));ActionButton(modActions,"Atualizar",100,()=>RefreshMods());
        var files=Page("Mundos e packs");var packs=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=1,RowCount=2,Padding=new Padding(20)};packs.RowStyles.Add(new RowStyle(SizeType.Absolute,64));packs.RowStyles.Add(new RowStyle(SizeType.Percent,100));files.Controls.Add(packs);packs.Controls.Add(new Label{Text="Seus mundos, texturas e shaders ficam separados por versão. Faça backups antes de remover mods.",Dock=DockStyle.Fill,ForeColor=Color.Gainsboro},0,0);
        var packActions=new FlowLayoutPanel{Dock=DockStyle.Fill,WrapContents=true};packs.Controls.Add(packActions,0,1);
        ActionButton(packActions,"Mundos salvos",160,()=>OpenDir(Path.Combine(Home,"saves")));ActionButton(packActions,"Texturas",130,()=>OpenDir(Path.Combine(Home,"resourcepacks")));ActionButton(packActions,"Shaders",130,()=>OpenDir(Path.Combine(Home,"shaderpacks")));ActionButton(packActions,"Pasta do jogo",150,()=>OpenDir(Home));ActionButton(packActions,"Backup dos mundos",190,()=>Backup());ActionButton(packActions,"Importar textura",170,()=>Pack("resourcepacks","ZIP|*.zip"));ActionButton(packActions,"Importar shader",170,()=>Pack("shaderpacks","Shader|*.hshader;*.zip"));
        var settings=Page("Instalação");settingsGrid=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=2,RowCount=9,Padding=new Padding(18),AutoScroll=true};settingsGrid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,100));settingsGrid.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute,130));for(int i=0;i<8;i++)settingsGrid.RowStyles.Add(new RowStyle(SizeType.Absolute,i%2==0?26:45));settingsGrid.RowStyles.Add(new RowStyle(SizeType.Percent,100));settings.Controls.Add(settingsGrid);
        Field("Motor nativo",engine,0,false);Field("Minecraft original",minecraft,2,false);Field("Server.jar (detectado automaticamente)",server,4,true);Field("Java / JDK (somente preparação)",java,6,false);
        var find=new FlowLayoutPanel{Dock=DockStyle.Fill};settingsGrid.Controls.Add(find,0,8);settingsGrid.SetColumnSpan(find,2);ActionButton(find,"Detectar server.jar",185,()=>DetectServer());ActionButton(find,"Salvar configurações",185,()=>{SaveProfile();MessageBox.Show("Configurações salvas.");});
        var diag=Page("Diagnóstico");log.Multiline=true;log.ReadOnly=true;log.ScrollBars=ScrollBars.Both;log.WordWrap=false;log.BackColor=bg;log.ForeColor=Color.Gainsboro;log.Font=new Font("Consolas",9);log.BorderStyle=BorderStyle.None;log.Dock=DockStyle.Fill;diag.Controls.Add(log);
        var foot=new TableLayoutPanel{Dock=DockStyle.Fill,ColumnCount=2,RowCount=1,Padding=new Padding(0,12,0,0)};foot.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,62));foot.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,38));layout.Controls.Add(foot,0,2);
        foot.Controls.Add(new Label{Text="RustCraft  •  Sem login Microsoft  •  Motor Horizon",ForeColor=Color.Silver,Dock=DockStyle.Fill,TextAlign=ContentAlignment.MiddleLeft},0,0);
        play.Text="JOGAR OFFLINE";play.Font=new Font("Segoe UI",14,FontStyle.Bold);play.BackColor=accent;play.ForeColor=Color.White;play.FlatStyle=FlatStyle.Flat;play.FlatAppearance.BorderSize=0;play.Dock=DockStyle.Fill;play.Cursor=Cursors.Hand;foot.Controls.Add(play,1,0);play.Click+=async(s,e)=>await Start();
        version.SelectedIndexChanged+=(s,e)=>{if(previousVersion>=0)SaveProfileFor(previousVersion==1?"1.8.1":"26.3");previousVersion=version.SelectedIndex;LoadProfile();};version.SelectedIndex=0;FormClosing+=(s,e)=>{if(busy){e.Cancel=true;MessageBox.Show("Encerre o jogo ou a preparação primeiro.");}else SaveProfile();};
    }
    TabPage Page(string name){var p=new TabPage(name);p.BackColor=panel;p.ForeColor=Color.White;tabs.TabPages.Add(p);return p;}
    Button MakeButton(string text,int width,Action a){var b=new Button{Text=text,Width=width,Height=38,Margin=new Padding(0,0,8,8),FlatStyle=FlatStyle.Flat,BackColor=Color.FromArgb(40,56,66),ForeColor=Color.White,Cursor=Cursors.Hand};b.FlatAppearance.BorderSize=0;b.Click+=(s,e)=>{if(!busy)try{a();}catch(Exception ex){MessageBox.Show(ex.Message);}};return b;}
    void ActionButton(FlowLayoutPanel p,string text,int width,Action a){p.Controls.Add(MakeButton(text,width,a));}
    void Field(string label,TextBox t,int row,bool file){
        var l=new Label{Text=label,Dock=DockStyle.Fill,ForeColor=Color.Gainsboro};settingsGrid.Controls.Add(l,0,row);settingsGrid.SetColumnSpan(l,2);
        t.Dock=DockStyle.Fill;t.BackColor=bg;t.ForeColor=Color.White;t.BorderStyle=BorderStyle.FixedSingle;t.Margin=new Padding(0,4,12,8);settingsGrid.Controls.Add(t,0,row+1);
        var b=MakeButton("Selecionar",115,()=>{if(file){using(var d=new OpenFileDialog{Filter="Java|*.jar"})if(d.ShowDialog()==DialogResult.OK){t.Text=d.FileName;DetectServer();}}else{using(var d=new FolderBrowserDialog())if(d.ShowDialog()==DialogResult.OK)t.Text=d.SelectedPath;}SaveProfile();});b.Dock=DockStyle.Fill;b.Margin=new Padding(0,0,0,8);settingsGrid.Controls.Add(b,1,row+1);
    }
    public int TestLayout(){
        Show();foreach(var sz in new[]{new Size(800,620),new Size(1050,700),new Size(1600,900)}){ClientSize=sz;tabs.SelectedIndex=3;Application.DoEvents();settingsGrid.PerformLayout();foreach(int row in new[]{1,3,5,7}){var a=settingsGrid.GetControlFromPosition(0,row);var b=settingsGrid.GetControlFromPosition(1,row);if(a==null||b==null||a.Bounds.IntersectsWith(b.Bounds)||b.Right>settingsGrid.ClientSize.Width)return 11;}}Close();return 0;
    }
    void DetectServer(){
        if(Version!="26.3"){serverState.Text="O perfil clássico exige recursos próprios.";return;}
        string f=RustCraft.FindServer(server.Text.Trim(),minecraft.Text.Trim());
        if(f!=""){server.Text=f;serverState.Text="Recursos locais: server.jar 26.3 validado e armazenado.";serverState.ForeColor=Color.LightGreen;SaveProfile();}
        else{serverState.Text="server.jar: só será solicitado se for necessário preparar o jogo.";serverState.ForeColor=Color.Silver;}
    }
    void LoadProfile(){
        string oldbin=Path.Combine(RustCraft.Base,"bin"), oldversions=Path.Combine(RustCraft.Old,"launcher","versions");
        engine.Text=Version=="26.3"?oldbin:"";
        if(Version=="26.3"&&Directory.Exists(oldversions)){
            foreach(string d in Directory.GetDirectories(oldversions).OrderByDescending(Directory.GetLastWriteTimeUtc)){if(File.Exists(Path.Combine(d,"horizon-client.exe"))&&File.Exists(Path.Combine(d,".installed"))){engine.Text=d;break;}}
        }
        minecraft.Text=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),".minecraft");server.Text="";java.Text=Path.Combine(RustCraft.Base,"jdk");
        if(File.Exists(Profile)){var a=File.ReadAllLines(Profile);if(a.Length>=4){engine.Text=a[0];minecraft.Text=a[1];server.Text=a[2];java.Text=a[3];}}
        bool installed=File.Exists(Path.Combine(engine.Text,"horizon-client.exe"));
        status.Text=installed?"Motor localizado":Version=="26.3"?"Selecione o motor":"Porte ainda indisponível";status.ForeColor=installed?Color.LightGreen:Color.Khaki;
        heroTitle.Text=Version=="26.3"?"Minecraft 26.3":"Minecraft 1.8.1";
        heroInfo.Text=Version=="26.3"?"Motor Rust nativo. Jogue localmente e gerencie seus mods, mundos e pacotes.":"Perfil clássico separado. O motor desta versão ainda precisa ser portado.";
        DetectServer();RefreshMods();
    }
    void SaveProfile(){SaveProfileFor(Version);}
    void SaveProfileFor(string v){string p=Path.Combine(RustCraft.Data,"profiles",v+".txt");Directory.CreateDirectory(Path.GetDirectoryName(p));File.WriteAllLines(p,new[]{engine.Text,minecraft.Text,server.Text,java.Text});}
    void Write(string line){lock(this){File.AppendAllText(logfile,line+Environment.NewLine);}if(IsHandleCreated)BeginInvoke((Action)(()=>{if(!IsDisposed){if(log.TextLength>200000)log.Clear();log.AppendText(line+Environment.NewLine);}}));}
    void RefreshMods(){entries.Clear();mods.Items.Clear();Directory.CreateDirectory(ModDir);foreach(string f in Directory.GetFiles(ModDir,"*.hmod"))try{var m=Mod.Read(f);entries.Add(m);mods.Items.Add(new ListViewItem(new[]{m.Name==""?m.Id:m.Name,m.Version,m.Kind,Mod.Enabled(Cfg,m.Id)?"Ativado":"Desativado"}));}catch(Exception ex){mods.Items.Add(new ListViewItem(new[]{Path.GetFileName(f),"","Invalido",ex.Message}));entries.Add(null);}}
    Mod Selected(){if(mods.SelectedIndices.Count==0)return null;return entries[mods.SelectedIndices[0]];}
    void InstallMod(){using(var d=new OpenFileDialog{Filter="Horizon mod|*.hmod|Java mod (requer porte)|*.jar",Multiselect=true}){if(d.ShowDialog()!=DialogResult.OK)return;foreach(string f in d.FileNames){if(Path.GetExtension(f).Equals(".jar",StringComparison.OrdinalIgnoreCase)){MessageBox.Show("JAR Java nao executa em Rust. Necessita conversao. Nenhum arquivo instalado.");continue;}var m=Mod.Read(f);if(m.Kind=="Nativo Rust"){MessageBox.Show("Mod nativo requer compilacao para o commit exato do motor. Ainda nao integrado.");continue;}if(Version=="26.3"&&m.Api!="0.2"){MessageBox.Show("API incompativel: "+m.Api);continue;}if(Version!="26.3"){MessageBox.Show("Valide primeiro um motor e sua API para esta versao.");continue;}string dest=Path.Combine(ModDir,m.Id+".hmod");if(File.Exists(dest)||entries.Any(e=>e!=null&&e.Id==m.Id)){MessageBox.Show("Ja existe mod com id "+m.Id+". Remova a versao anterior primeiro.");continue;}if(MessageBox.Show("Instalar "+m.Id+" de fonte local? Use apenas autores confiaveis.","Mod local",MessageBoxButtons.YesNo)!=DialogResult.Yes)continue;File.Copy(f,dest);Mod.Toggle(Cfg,m.Id,true);}RefreshMods();}}
    void ToggleMod(){var m=Selected();if(m==null)return;Mod.Toggle(Cfg,m.Id,!Mod.Enabled(Cfg,m.Id));RefreshMods();}
    void RemoveMod(){var m=Selected();if(m==null)return;if(MessageBox.Show("Remover "+m.Id+"? Mundos com esse mod podem perder conteudo. Faca backup.","Remover",MessageBoxButtons.YesNo)!=DialogResult.Yes)return;Mod.Toggle(Cfg,m.Id,false);File.Delete(m.Pathname);RefreshMods();}
    void OpenDir(string p){Directory.CreateDirectory(p);Process.Start("explorer.exe",Runner.Quote(p));}
    void Backup(){string saves=Path.Combine(Home,"saves");if(!Directory.Exists(saves))throw new Exception("Sem mundos salvos.");string b=Path.Combine(RustCraft.Data,"backups");Directory.CreateDirectory(b);string f=Path.Combine(b,Version+"-"+DateTime.Now.ToString("yyyyMMdd-HHmmss")+".zip");ZipFile.CreateFromDirectory(saves,f,CompressionLevel.Fastest,false);MessageBox.Show("Backup: "+f);}
    void Pack(string dir,string filter){using(var d=new OpenFileDialog{Filter=filter})if(d.ShowDialog()==DialogResult.OK){string target=Path.Combine(Home,dir);Directory.CreateDirectory(target);File.Copy(d.FileName,Path.Combine(target,Path.GetFileName(d.FileName)),false);MessageBox.Show("Importado. Ative no menu do jogo.");}}
    async Task Start(){
        string v=Version,h=Home,e=engine.Text.Trim(),mc=minecraft.Text.Trim(),sj=server.Text.Trim(),j=java.Text.Trim();SaveProfile();
        if(!File.Exists(Path.Combine(e,"horizon-client.exe"))){MessageBox.Show(v=="1.8.1"?"O porte 1.8.1 ainda nao existe nesta entrega. Selecione uma compilacao nativa compativel quando disponivel.":"Selecione a pasta do motor.");return;}
        if(MessageBox.Show("Teste de desenvolvimento, somente single-player, com arquivos de uma copia legitima. Recomendado: VM offline sem credenciais. Continuar?","RustCraft",MessageBoxButtons.YesNo)!=DialogResult.Yes)return;
        busy=true;play.Enabled=false;version.Enabled=false;tabs.Enabled=false;play.Text="EXECUTANDO...";
        try{await Task.Run(()=>Launch(v,h,e,mc,sj,j));Write("Jogo encerrado normalmente.");}
        catch(Exception ex){Write("ERRO: "+ex.Message);MessageBox.Show(ex.Message);}
        finally{busy=false;play.Enabled=true;version.Enabled=true;tabs.Enabled=true;play.Text="JOGAR OFFLINE";tabs.SelectedIndex=4;}
    }
    void Launch(string v,string home,string bin,string mc,string sj,string java){
        Directory.CreateDirectory(home);string exe=Path.Combine(bin,"horizon-client.exe"), prep=Path.Combine(bin,"horizon-prepare.exe");
        var api=Runner.Api(exe,home);if(!api.ContainsKey("minecraft"))throw new Exception("Motor nao informa a versao."); if(api["minecraft"].ToString()!=v)throw new Exception("Motor pertence a outra versao: "+api["minecraft"]);
        foreach(string flag in new[]{"--developer-single-player","--resources","--game-dir","--home"})if(!Runner.Has(api,flag))throw new Exception("Motor nao oferece API offline requerida: "+flag);
        string root=bin,resources=Path.Combine(bin,".local","horizon-client",v);
        if(!File.Exists(Path.Combine(root,"research-lock.json"))){
            string oldsrc=Path.Combine(RustCraft.Old,"source");
            if(v=="26.3"&&File.Exists(Path.Combine(oldsrc,"research-lock.json")))root=oldsrc;
            else if(v=="26.3"&&File.Exists(Path.Combine(RustCraft.Base,"source.zip"))){
                root=Path.Combine(RustCraft.Data,"source",RustCraft.Rev);
                if(!Directory.Exists(root)){string tmp=root+".partial";if(Directory.Exists(tmp))Directory.Delete(tmp,true);Directory.CreateDirectory(Path.GetDirectoryName(root));ZipFile.ExtractToDirectory(Path.Combine(RustCraft.Base,"source.zip"),tmp);Directory.Move(tmp,root);}
            }else throw new Exception("Falta research-lock.json e fonte de preparacao para este motor.");
            resources=Path.Combine(root,".local","horizon-client",v);
        }
        if(!File.Exists(prep))throw new Exception("horizon-prepare.exe ausente.");
        bool ready=false;try{Runner.Exec(prep,root,home,java,Write,"--root",root,"--output",resources,"--check");ready=true;}catch{Write("Preparacao inicial ou reparo necessario.");}
        if(!ready){if(v=="26.3"){string found=RustCraft.FindServer(sj,mc);if(found!=""){sj=found;Write("server.jar 26.3 localizado e verificado automaticamente.");}}var a=new List<string>{"--root",root,"--output",resources,"--prepare","--minecraft-dir",mc};if(File.Exists(sj)){a.Add("--server-jar");a.Add(sj);}if(Directory.Exists(java)){a.Add("--java-home");a.Add(java);}Runner.Exec(prep,root,home,java,Write,a.ToArray());Runner.Exec(prep,root,home,java,Write,"sounds","--root",root,"--output",resources,"--minecraft-dir",mc);Runner.Exec(prep,root,home,java,Write,"--root",root,"--output",resources,"--check");}
        Write("Iniciando motor diretamente, sem horizon-launcher.exe e sem sessao Microsoft.");
        Runner.Exec(exe,home,home,java,Write,"--developer-single-player","--resources",resources,"--game-dir",home,"--home",home);
    }
}
