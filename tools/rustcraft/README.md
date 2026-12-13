# RustCraft — launcher independente
Interface Windows x64, baseada no motor aberto Horizon (LGPL-3.0-or-later).
Modo de desenvolvimento single-player, para teste com arquivos originais de uma cópia legítima.
Não solicita login Microsoft, não lê tokens nem implementa autenticação. Não é um sandbox;
para testar executáveis e mods desconhecidos, use uma VM isolada sem credenciais.

## Executar
- Atualização leve: coloque RustCraft.exe na pasta do pacote portátil anterior, ou selecione
  a pasta do motor instalado. O programa tenta reconhecer a instalação 26.3 anterior e reaproveita os mundos.
- Distribuição completa: extraia tudo, execute RustCraft.exe, selecione a pasta Minecraft original
  e o server.jar correspondente se a preparação inicial precisar.
- O launcher consulta --launch-api, verifica a versão e o modo de desenvolvimento, prepara
  recursos apenas quando --check falha e inicia horizon-client.exe diretamente.
- Nenhum Git nem horizon-launcher.exe é necessário em tempo de execução.

## Mods locais
Qualquer autor pode distribuir um .hmod compatível, sem catálogo obrigatório. Importe pela aba Mods locais.
A versão inicial gerencia mods de conteúdo e pacotes WASM reconhecidos pelo motor, usando o manifesto
horizon-mod.toml e horizon-mods.txt; o motor realiza suas próprias validações e pode recusar um mod.
A compilação de mods Rust nativos e conversão de JAR Forge/Fabric ainda não estão integradas.
Não execute mods não confiáveis; código nativo não é isolado. Faça backup dos mundos antes de remover mods.
Documentação: docs/modding/src/start/installing.md e docs/modding/src/reference/manifest.md.

## Perfis de versões
26.3: motor existente, commit 28dd8299b5bfb6fee5340fd33fc538d38bca3919.
1.8.1: perfil separado, sem motor distribuído nesta etapa. Requer porta real do motor e dos recursos.
Não aceita um executável 26.3 como 1.8.1. O porte deve separar registros legados, mapeamentos de blocos
e metadados, combate, geração de mundo, formatos de chunks/NBT, protocolo e recursos. A ferramenta
tools/version_port.py pressupõe formatos modernos; não basta trocar os hashes ou arquivos do jogo.
A versão 1.8.1 não é declarada compatível até existir implementação e testes de paridade.
