---
source: man ssh
upstream_version: OpenSSH_10.5p1, LibreSSL 3.3.6
updated: 2026-12-14
reference: https://man.openbsd.org/ssh
---

# ssh(1)

## NAME — ឈ្មោះ

**ssh** – កម្មវិធី client សម្រាប់ចូលប្រើម៉ាស៊ីនពីចម្ងាយ (remote login) របស់ OpenSSH

## SYNOPSIS — ទម្រង់ការប្រើ

```
ssh [-46AaCfGgKkMNnqsTtVvXxYyZ] [-B bind_interface] [-b bind_address] [-c cipher_spec]
    [-D [bind_address:]port] [-E log_file] [-e escape_char] [-F configfile] [-I pkcs11]
    [-i identity_file] [-J destination] [-L address] [-l login_name] [-m mac_spec] [-O ctl_cmd]
    [-o option] [-P tag] [-p port] [-R address] [-S ctl_path] [-W host:port]
    [-w local_tun[:remote_tun]] destination [command [argument ...]]
ssh [-Q query_option]
```

#### ឧទាហរណ៍

```bash
ssh user@server.example.com
```

ទម្រង់ទីមួយ៖ ចូលទៅម៉ាស៊ីនពីចម្ងាយ ហើយបើក login shell។

```bash
ssh user@server.example.com uptime
```

ទម្រង់ទីមួយ ដែលមាន `command`៖ ប្រតិបត្តិ `uptime` នៅលើម៉ាស៊ីនពីចម្ងាយ រួចចាកចេញ។

```bash
ssh -Q cipher
```

ទម្រង់ទីពីរ៖ បង្ហាញ cipher ដែល ssh គាំទ្រ ដោយមិនតភ្ជាប់ទៅណាទេ។

## DESCRIPTION — ការពិពណ៌នា

**ssh** (SSH client) គឺជាកម្មវិធីសម្រាប់ចូលទៅម៉ាស៊ីនពីចម្ងាយ និងសម្រាប់ប្រតិបត្តិពាក្យបញ្ជានៅលើម៉ាស៊ីនពីចម្ងាយ។ វាមានគោលបំណងផ្តល់ការទំនាក់ទំនងដែលមានសុវត្ថិភាព និងបានអ៊ិនគ្រីប រវាងម៉ាស៊ីនពីរដែលមិនទុកចិត្តគ្នា តាមបណ្តាញដែលគ្មានសុវត្ថិភាព។ ការតភ្ជាប់ X11, port TCP ណាមួយ និង Unix-domain socket ក៏អាចបញ្ជូនបន្ត (forward) តាមឆានែលសុវត្ថិភាពនេះបានដែរ។

**ssh** តភ្ជាប់ និងចូលទៅ `destination` ដែលបានបញ្ជាក់ ដែលអាចសរសេរជា `[user@]hostname` ឬជា URI ទម្រង់ `ssh://[user@]hostname[:port]`។ អ្នកប្រើត្រូវបញ្ជាក់អត្តសញ្ញាណរបស់ខ្លួនទៅម៉ាស៊ីនពីចម្ងាយ ដោយប្រើវិធីសាស្ត្រមួយក្នុងចំណោមវិធីសាស្ត្រជាច្រើន (មើលខាងក្រោម)។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com
ssh ssh://user@server.example.com:2222
```

បន្ទាត់ទីមួយប្រើទម្រង់ `[user@]hostname`។ បន្ទាត់ទីពីរប្រើទម្រង់ URI ដែលមាន port ផងដែរ។

ប្រសិនបើបញ្ជាក់ `command` វានឹងត្រូវប្រតិបត្តិនៅលើម៉ាស៊ីនពីចម្ងាយ ជំនួសឱ្យ login shell។ អាចផ្តល់បន្ទាត់ពាក្យបញ្ជាពេញលេញជា `command` ឬវាអាចមាន argument បន្ថែម។ បើមាន argument ទាំងនោះនឹងត្រូវភ្ជាប់បន្តពីក្រោយ command ដោយបំបែកដោយដកឃ្លា មុនពេលផ្ញើទៅ server ដើម្បីប្រតិបត្តិ។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com df -h /var
```

ផ្ញើ `df -h /var` ទៅ server ដើម្បីប្រតិបត្តិ ហើយបង្ហាញលទ្ធផលនៅក្នុង terminal របស់អ្នក។

ជម្រើស (option) មានដូចខាងក្រោម៖

### `-4` / `-6`

`-4` បង្ខំឱ្យ **ssh** ប្រើតែអាសយដ្ឋាន IPv4 ប៉ុណ្ណោះ។

`-6` បង្ខំឱ្យ **ssh** ប្រើតែអាសយដ្ឋាន IPv6 ប៉ុណ្ណោះ។

#### ឧទាហរណ៍

```bash
ssh -4 user@server.example.com
ssh -6 user@server.example.com
```

ប្រើ `-4` ពេល IPv6 របស់បណ្តាញមានបញ្ហា ហើយប្រើ `-6` ពេលចង់សាកល្បងការតភ្ជាប់តាម IPv6។

### `-A`

បើកការបញ្ជូនបន្តការតភ្ជាប់ពី authentication agent ដូចជា ssh-agent(1)។ អាចកំណត់វាតាមម៉ាស៊ីននីមួយៗក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។

គួរបើក agent forwarding ដោយប្រុងប្រយ័ត្ន។ អ្នកប្រើដែលអាចរំលងសិទ្ធិឯកសារនៅលើម៉ាស៊ីនពីចម្ងាយ (សម្រាប់ Unix-domain socket របស់ agent) អាចចូលប្រើ agent មូលដ្ឋានតាមការតភ្ជាប់ដែលបានបញ្ជូនបន្ត។ អ្នកវាយប្រហារមិនអាចយក key ចេញពី agent បានទេ ប៉ុន្តែពួកគេអាចធ្វើប្រតិបត្តិការលើ key ដែលអនុញ្ញាតឱ្យពួកគេផ្ទៀងផ្ទាត់អត្តសញ្ញាណដោយប្រើ identity ដែលបានផ្ទុកក្នុង agent។ ជម្រើសដែលមានសុវត្ថិភាពជាងអាចជាការប្រើ jump host (មើល `-J`)។

#### ឧទាហរណ៍

```bash
ssh -A user@server.example.com
```

បន្ទាប់ពីចូលហើយ អ្នកអាចប្រើ key នៅក្នុង ssh-agent លើម៉ាស៊ីនរបស់អ្នក ដើម្បី `git pull` ពី server នោះ ដោយមិនចាំបាច់ចម្លង private key ទៅទីនោះ។

### `-a`

បិទការបញ្ជូនបន្តការតភ្ជាប់ authentication agent។

#### ឧទាហរណ៍

```bash
ssh -a user@server.example.com
```

បិទ agent forwarding សម្រាប់ការតភ្ជាប់នេះ ទោះបីឯកសារកំណត់រចនាសម្ព័ន្ធបើក `ForwardAgent` ក៏ដោយ។

### `-B bind_interface`

ភ្ជាប់ (bind) ទៅអាសយដ្ឋានរបស់ `bind_interface` មុនពេលព្យាយាមតភ្ជាប់ទៅម៉ាស៊ីនគោលដៅ។ វាមានប្រយោជន៍តែលើប្រព័ន្ធដែលមានអាសយដ្ឋានច្រើនជាងមួយប៉ុណ្ណោះ។

#### ឧទាហរណ៍

```bash
ssh -B en1 user@server.example.com
```

ចេញតាម interface `en1` (ឧ. Wi-Fi) ជំនួសឱ្យ interface លំនាំដើម។

### `-b bind_address`

ប្រើ `bind_address` នៅលើម៉ាស៊ីនមូលដ្ឋានជាអាសយដ្ឋានប្រភពនៃការតភ្ជាប់។ មានប្រយោជន៍តែលើប្រព័ន្ធដែលមានអាសយដ្ឋានច្រើនជាងមួយប៉ុណ្ណោះ។

#### ឧទាហរណ៍

```bash
ssh -b 192.0.2.15 user@server.example.com
```

ការតភ្ជាប់ចេញពីអាសយដ្ឋាន `192.0.2.15` ដែលមានប្រយោជន៍ពេល firewall របស់ server អនុញ្ញាតតែ IP នោះ។

### `-C`

ស្នើសុំការបង្ហាប់ (compression) ទិន្នន័យទាំងអស់ (រួមទាំង stdin, stdout, stderr និងទិន្នន័យសម្រាប់ការតភ្ជាប់ X11, TCP និង Unix-domain ដែលបានបញ្ជូនបន្ត)។ algorithm បង្ហាប់គឺដូចគ្នានឹងអ្វីដែល gzip(1) ប្រើ។ ការបង្ហាប់មានប្រយោជន៍លើខ្សែ modem និងការតភ្ជាប់យឺតផ្សេងទៀត ប៉ុន្តែនឹងធ្វើឱ្យយឺតជាងមុនលើបណ្តាញលឿន។ តម្លៃលំនាំដើមអាចកំណត់តាមម៉ាស៊ីននីមួយៗក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ។ មើល option `Compression` ក្នុង ssh_config(5)។

#### ឧទាហរណ៍

```bash
ssh -C user@server.example.com 'cat /var/log/syslog' > syslog.txt
```

បង្ហាប់ log អត្ថបទពេលទាញយកតាមបណ្តាញយឺត។

### `-c cipher_spec`

ជ្រើសរើស cipher សម្រាប់អ៊ិនគ្រីប session។ `cipher_spec` គឺជាបញ្ជី cipher ដែលបំបែកដោយសញ្ញាក្បៀស តាមលំដាប់អាទិភាព។ មើល keyword `Ciphers` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
ssh -c chacha20-poly1305@openssh.com,aes256-gcm@openssh.com user@server.example.com
```

សាកល្បង `chacha20-poly1305` មុន បើ server មិនគាំទ្រ ទើបប្រើ `aes256-gcm`។ ប្រើ `ssh -Q cipher` ដើម្បីមើល cipher ដែលមាន។

### `-D [bind_address:]port`

កំណត់ការបញ្ជូនបន្ត port កម្រិតកម្មវិធីបែប "dynamic" នៅខាងមូលដ្ឋាន។ វាដំណើរការដោយបង្កើត socket មួយដើម្បីស្តាប់ `port` នៅខាងមូលដ្ឋាន ដែលអាចភ្ជាប់ទៅ `bind_address` ដែលបានបញ្ជាក់។ រាល់ពេលមានការតភ្ជាប់មក port នេះ ការតភ្ជាប់នឹងត្រូវបញ្ជូនបន្តតាមឆានែលសុវត្ថិភាព ហើយ protocol របស់កម្មវិធីត្រូវបានប្រើដើម្បីកំណត់ថាត្រូវតភ្ជាប់ទៅណាពីម៉ាស៊ីនពីចម្ងាយ។ បច្ចុប្បន្នគាំទ្រ protocol SOCKS4 និង SOCKS5 ហើយ **ssh** នឹងដើរតួជា SOCKS server។ មានតែ root ទេដែលអាចបញ្ជូនបន្ត privileged port។ ការបញ្ជូនបន្ត port បែប dynamic ក៏អាចកំណត់ក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។

អាសយដ្ឋាន IPv6 អាចបញ្ជាក់ដោយដាក់អាសយដ្ឋាននោះក្នុងតង្កៀបជ្រុង។ មានតែ superuser ទេដែលអាចបញ្ជូនបន្ត privileged port។ តាមលំនាំដើម port មូលដ្ឋានត្រូវបាន bind តាមការកំណត់ `GatewayPorts`។ ប៉ុន្តែអាចប្រើ `bind_address` ច្បាស់លាស់ ដើម្បី bind ការតភ្ជាប់ទៅអាសយដ្ឋានជាក់លាក់មួយ។ `bind_address` ជា "localhost" មានន័យថា port ស្តាប់សម្រាប់ប្រើក្នុងម៉ាស៊ីនប៉ុណ្ណោះ ចំណែកអាសយដ្ឋានទទេ ឬ `*` មានន័យថា port អាចប្រើបានពីគ្រប់ interface។

#### ឧទាហរណ៍

```bash
ssh -D 1080 -N user@server.example.com
curl --socks5-hostname localhost:1080 https://example.com
```

បង្កើត SOCKS proxy នៅ `localhost:1080` ហើយ traffic របស់ `curl` ចេញទៅ Internet ពី server។

```bash
ssh -D 127.0.0.1:1080 -N user@server.example.com
ssh -D '[::1]:1080' -N user@server.example.com
```

bind proxy ទៅ IPv4 ឬ IPv6 loopback ដើម្បីកុំឱ្យម៉ាស៊ីនផ្សេងក្នុងបណ្តាញប្រើវាបាន។

### `-E log_file`

បន្ថែម debug log ទៅ `log_file` ជំនួសឱ្យ standard error។

#### ឧទាហរណ៍

```bash
ssh -v -E ssh-debug.log user@server.example.com
```

រក្សាទុក debug output ក្នុង `ssh-debug.log` ដើម្បីពិនិត្យបញ្ហាការតភ្ជាប់នៅពេលក្រោយ។

### `-e escape_char`

កំណត់តួអក្សរ escape សម្រាប់ session ដែលមាន pty (លំនាំដើម៖ `~`)។ តួអក្សរ escape ត្រូវបានស្គាល់តែនៅដើមបន្ទាត់ប៉ុណ្ណោះ។ តួអក្សរ escape ដែលតាមដោយចំណុច (`.`) បិទការតភ្ជាប់ តាមដោយ control-Z ផ្អាកការតភ្ជាប់ ហើយតាមដោយខ្លួនវាផ្ទាល់ ផ្ញើតួអក្សរ escape មួយដង។ ការកំណត់តួអក្សរទៅ "none" បិទ escape ទាំងអស់ ហើយធ្វើឱ្យ session ថ្លាទាំងស្រុង។

#### ឧទាហរណ៍

```bash
ssh -e '^' user@server.example.com
ssh -e none user@server.example.com
```

បន្ទាត់ទីមួយប្តូរ escape ទៅ `^` (បិទការតភ្ជាប់ដោយ `^.`)។ បន្ទាត់ទីពីរបិទ escape ទាំងអស់ ដែលមានប្រយោជន៍ពេលផ្ញើទិន្នន័យ binary តាម session។

### `-F configfile`

បញ្ជាក់ឯកសារកំណត់រចនាសម្ព័ន្ធផ្ទាល់ខ្លួនជំនួស។ ប្រសិនបើផ្តល់ឯកសារកំណត់រចនាសម្ព័ន្ធនៅលើបន្ទាត់ពាក្យបញ្ជា ឯកសារកំណត់រចនាសម្ព័ន្ធសម្រាប់ប្រព័ន្ធទាំងមូល (`/etc/ssh/ssh_config`) នឹងត្រូវមិនអើពើ។ ឯកសារលំនាំដើមសម្រាប់អ្នកប្រើគឺ `~/.ssh/config`។ ប្រសិនបើកំណត់ជា "none" នឹងមិនអានឯកសារកំណត់រចនាសម្ព័ន្ធណាមួយទេ។

#### ឧទាហរណ៍

```bash
ssh -F ~/work/ssh_config build-server
ssh -F none user@server.example.com
```

បន្ទាត់ទីមួយប្រើឯកសារ config សម្រាប់ការងារ។ បន្ទាត់ទីពីរតភ្ជាប់ដោយគ្មាន config ដើម្បីពិនិត្យថាបញ្ហាមកពី config ឬអត់។

### `-f`

ស្នើឱ្យ **ssh** ទៅដំណើរការក្នុង background មុនពេលប្រតិបត្តិពាក្យបញ្ជា។ វាមានប្រយោជន៍ពេល **ssh** នឹងសួរពាក្យសម្ងាត់ ឬ passphrase ប៉ុន្តែអ្នកប្រើចង់ឱ្យវានៅ background។ វាបញ្ជាក់ `-n` ដោយស្វ័យប្រវត្តិ។ វិធីដែលណែនាំសម្រាប់បើកកម្មវិធី X11 នៅម៉ាស៊ីនពីចម្ងាយ គឺប្រើអ្វីមួយដូចជា `ssh -f host xterm`។

ប្រសិនបើ option `ExitOnForwardFailure` ត្រូវបានកំណត់ជា "yes" នោះ client ដែលចាប់ផ្តើមដោយ `-f` នឹងរង់ចាំរហូតដល់ការបញ្ជូនបន្ត port ពីចម្ងាយទាំងអស់បង្កើតបានជោគជ័យ មុនពេលចូលទៅ background។ មើលការពិពណ៌នារបស់ `ForkAfterAuthentication` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានលម្អិត។

#### ឧទាហរណ៍

```bash
ssh -f -N -L 5432:localhost:5432 user@server.example.com
```

បើក tunnel ទៅ PostgreSQL រួចចូលទៅ background ដើម្បីឱ្យ terminal ទំនេរ។

```bash
ssh -f -o ExitOnForwardFailure=yes -N -R 8080:localhost:3000 user@server.example.com
```

ចូល background តែពេល remote forward បង្កើតបានជោគជ័យប៉ុណ្ណោះ បើ port 8080 នៅ server ជាប់ប្រើ ssh នឹងបរាជ័យភ្លាម។

### `-G`

ធ្វើឱ្យ **ssh** បោះពុម្ពការកំណត់រចនាសម្ព័ន្ធរបស់វា បន្ទាប់ពីវាយតម្លៃ block `Host` និង `Match` រួចចាកចេញ។

#### ឧទាហរណ៍

```bash
ssh -G build-server | grep -E '^(hostname|user|port|identityfile) '
```

មើលថា ssh នឹងប្រើ hostname, user, port និង key មួយណាសម្រាប់ `build-server` ដោយមិនតភ្ជាប់។

### `-g`

អនុញ្ញាតឱ្យម៉ាស៊ីនពីចម្ងាយតភ្ជាប់ទៅ port មូលដ្ឋានដែលបានបញ្ជូនបន្ត។ ប្រសិនបើប្រើលើការតភ្ជាប់ multiplexed នោះត្រូវបញ្ជាក់ option នេះនៅលើ master process។

#### ឧទាហរណ៍

```bash
ssh -g -N -L 8080:localhost:80 user@server.example.com
```

ម៉ាស៊ីនផ្សេងក្នុងបណ្តាញរបស់អ្នកអាចចូល `http://<IP-របស់អ្នក>:8080` ហើយទៅដល់ web server នៅលើ `server.example.com`។

### `-I pkcs11`

បញ្ជាក់ PKCS#11 shared library ដែល **ssh** គួរប្រើដើម្បីទំនាក់ទំនងជាមួយ PKCS#11 token ដែលផ្តល់ key សម្រាប់ការផ្ទៀងផ្ទាត់អ្នកប្រើ។ ការប្រើ option នេះនឹងបិទ `UseKeychain`។

#### ឧទាហរណ៍

```bash
ssh -I /usr/local/lib/opensc-pkcs11.so user@server.example.com
```

ចូលដោយប្រើ key នៅលើ smart card ឬ YubiKey តាម OpenSC។

### `-i identity_file`

ជ្រើសរើសឯកសារដែល identity (private key) សម្រាប់ការផ្ទៀងផ្ទាត់ដោយ public key ត្រូវបានអាន។ អ្នកក៏អាចបញ្ជាក់ឯកសារ public key ដើម្បីប្រើ private key ដែលត្រូវគ្នាដែលបានផ្ទុកក្នុង ssh-agent(1) ពេលដែលឯកសារ private key មិនមាននៅក្នុងម៉ាស៊ីន។ លំនាំដើមគឺ `~/.ssh/id_rsa`, `~/.ssh/id_ecdsa`, `~/.ssh/id_ecdsa_sk`, `~/.ssh/id_ed25519`, `~/.ssh/id_ed25519_sk` និង `~/.ssh/id_mldsa44_ed25519`។ ឯកសារ identity ក៏អាចបញ្ជាក់តាមម៉ាស៊ីននីមួយៗក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។ អាចមាន option `-i` ច្រើន (និង identity ច្រើនដែលបញ្ជាក់ក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ)។ ប្រសិនបើគ្មាន certificate ណាត្រូវបានបញ្ជាក់ច្បាស់ដោយ directive `CertificateFile` នោះ **ssh** ក៏នឹងព្យាយាមផ្ទុកព័ត៌មាន certificate ពីឈ្មោះឯកសារដែលបានមកពីការបន្ថែម `-cert.pub` ទៅឈ្មោះឯកសារ identity។

#### ឧទាហរណ៍

```bash
ssh -i ~/.ssh/deploy_ed25519 deploy@server.example.com
```

ប្រើ key ជាក់លាក់សម្រាប់ deploy ជំនួសឱ្យ key លំនាំដើម។

```bash
ssh -i ~/.ssh/id_ed25519.pub user@server.example.com
```

ផ្តល់តែ public key ដើម្បីឱ្យ ssh ប្រើ private key ដែលត្រូវគ្នានៅក្នុង ssh-agent (ឧ. key ក្នុង password manager)។

### `-J destination`

តភ្ជាប់ទៅម៉ាស៊ីនគោលដៅ ដោយដំបូងបង្កើតការតភ្ជាប់ ssh ទៅ jump host ដែលពិពណ៌នាដោយ `destination` រួចបង្កើតការបញ្ជូនបន្ត TCP ទៅគោលដៅចុងក្រោយពីទីនោះ។ អាចបញ្ជាក់ jump hop ច្រើនដោយបំបែកដោយសញ្ញាក្បៀស។ អាសយដ្ឋាន IPv6 អាចបញ្ជាក់ដោយដាក់ក្នុងតង្កៀបជ្រុង។ នេះជាផ្លូវកាត់សម្រាប់បញ្ជាក់ directive `ProxyJump`។ សូមចំណាំថា directive ដែលផ្តល់នៅលើបន្ទាត់ពាក្យបញ្ជាជាទូទៅអនុវត្តចំពោះម៉ាស៊ីនគោលដៅ មិនមែនចំពោះ jump host ទេ។ ប្រើ `~/.ssh/config` ដើម្បីកំណត់រចនាសម្ព័ន្ធសម្រាប់ jump host។

#### ឧទាហរណ៍

```bash
ssh -J user@bastion.example.com user@10.0.0.5
```

ចូលម៉ាស៊ីន private `10.0.0.5` តាម bastion host។

```bash
ssh -J user@bastion.example.com,user@10.0.0.5 user@10.0.1.20
```

ឆ្លងកាត់ hop ពីរ មុនដល់ `10.0.1.20`។

### `-K`

បើកការផ្ទៀងផ្ទាត់ផ្អែកលើ GSSAPI និងការបញ្ជូនបន្ត (delegation) GSSAPI credential ទៅ server។

#### ឧទាហរណ៍

```bash
kinit user@EXAMPLE.COM
ssh -K user@server.example.com
```

ចូលដោយប្រើ Kerberos ticket ហើយ ticket នោះអាចប្រើបន្តនៅលើ server (ឧ. ដើម្បីចូលទៅ file share)។

### `-k`

បិទការបញ្ជូនបន្ត (delegation) GSSAPI credential ទៅ server។

#### ឧទាហរណ៍

```bash
ssh -k user@server.example.com
```

ចូលដោយ Kerberos ប៉ុន្តែមិនផ្ញើ ticket ទៅ server ដែលអ្នកមិនទុកចិត្តពេញលេញ។

### `-L [bind_address:]port:host:hostport` / `-L [bind_address:]port:remote_socket` / `-L local_socket:host:hostport` / `-L local_socket:remote_socket`

បញ្ជាក់ថាការតភ្ជាប់ទៅ port TCP ឬ Unix socket ដែលបានផ្តល់នៅលើម៉ាស៊ីនមូលដ្ឋាន (client) ត្រូវបញ្ជូនបន្តទៅ host និង port ឬ Unix socket ដែលបានផ្តល់នៅខាងម៉ាស៊ីនពីចម្ងាយ។ វាដំណើរការដោយបង្កើត socket មួយដើម្បីស្តាប់ port TCP នៅខាងមូលដ្ឋាន ដែលអាចភ្ជាប់ទៅ `bind_address` ដែលបានបញ្ជាក់ ឬស្តាប់ Unix socket។ រាល់ពេលមានការតភ្ជាប់ទៅ port ឬ socket មូលដ្ឋាន ការតភ្ជាប់នឹងត្រូវបញ្ជូនបន្តតាមឆានែលសុវត្ថិភាព ហើយការតភ្ជាប់ត្រូវបានបង្កើតទៅ `host` port `hostport` ឬទៅ Unix socket `remote_socket` ពីម៉ាស៊ីនពីចម្ងាយ។

ការបញ្ជូនបន្ត port ក៏អាចកំណត់ក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។ មានតែ superuser ទេដែលអាចបញ្ជូនបន្ត privileged port។ អាសយដ្ឋាន IPv6 អាចបញ្ជាក់ដោយដាក់ក្នុងតង្កៀបជ្រុង។

តាមលំនាំដើម port មូលដ្ឋានត្រូវបាន bind តាមការកំណត់ `GatewayPorts`។ ប៉ុន្តែអាចប្រើ `bind_address` ច្បាស់លាស់ ដើម្បី bind ការតភ្ជាប់ទៅអាសយដ្ឋានជាក់លាក់មួយ។ `bind_address` ជា "localhost" មានន័យថា port ស្តាប់សម្រាប់ប្រើក្នុងម៉ាស៊ីនប៉ុណ្ណោះ ចំណែកអាសយដ្ឋានទទេ ឬ `*` មានន័យថា port អាចប្រើបានពីគ្រប់ interface។

#### ឧទាហរណ៍

```bash
ssh -N -L 5432:localhost:5432 user@server.example.com
```

`port:host:hostport`៖ ភ្ជាប់ `localhost:5432` នៅម៉ាស៊ីនអ្នក ទៅ PostgreSQL ដែលស្តាប់តែ localhost នៅលើ server។

```bash
ssh -N -L 127.0.0.1:8080:10.0.0.7:80 user@server.example.com
```

`bind_address:port:host:hostport`៖ ចូល web server ក្នុងបណ្តាញ private `10.0.0.7` តាម `http://127.0.0.1:8080`។

```bash
ssh -N -L 2375:/var/run/docker.sock user@server.example.com
```

`port:remote_socket`៖ `DOCKER_HOST=tcp://localhost:2375 docker ps` នឹងនិយាយទៅ Docker daemon នៅលើ server។

```bash
ssh -N -L /tmp/db.sock:localhost:5432 user@server.example.com
```

`local_socket:host:hostport`៖ កម្មវិធីក្នុងម៉ាស៊ីនតភ្ជាប់ទៅ Unix socket `/tmp/db.sock` ហើយទៅដល់ port 5432 នៅលើ server។

```bash
ssh -N -L /tmp/docker.sock:/var/run/docker.sock user@server.example.com
```

`local_socket:remote_socket`៖ `DOCKER_HOST=unix:///tmp/docker.sock docker ps` ប្រើ Docker នៅលើ server តាម socket ទៅ socket។

### `-l login_name`

បញ្ជាក់អ្នកប្រើដែលត្រូវចូលនៅលើម៉ាស៊ីនពីចម្ងាយ។ វាក៏អាចបញ្ជាក់តាមម៉ាស៊ីននីមួយៗក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។

#### ឧទាហរណ៍

```bash
ssh -l admin server.example.com
```

ដូចគ្នានឹង `ssh admin@server.example.com`។

### `-M`

ដាក់ ssh client ក្នុងរបៀប "master" សម្រាប់ការចែករំលែកការតភ្ជាប់ (connection sharing)។ option `-M` ច្រើនដាក់ **ssh** ក្នុងរបៀប "master" ប៉ុន្តែទាមទារការបញ្ជាក់ដោយប្រើ ssh-askpass(1) មុនរាល់ប្រតិបត្តិការដែលផ្លាស់ប្តូរស្ថានភាព multiplexing (ឧ. ការបើក session ថ្មី)។ មើលការពិពណ៌នារបស់ `ControlMaster` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានលម្អិត។

#### ឧទាហរណ៍

```bash
ssh -M -S ~/.ssh/cm-%r@%h:%p -fN user@server.example.com
ssh -S ~/.ssh/cm-%r@%h:%p user@server.example.com uptime
```

បន្ទាត់ទីមួយបើក master connection ក្នុង background។ បន្ទាត់ទីពីរប្រើការតភ្ជាប់នោះឡើងវិញ ដូច្នេះវាដំណើរការភ្លាមដោយមិនចាំបាច់ផ្ទៀងផ្ទាត់ម្តងទៀត។

### `-m mac_spec`

បញ្ជី algorithm MAC (message authentication code) ដែលបំបែកដោយសញ្ញាក្បៀស តាមលំដាប់អាទិភាព។ មើល keyword `MACs` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
ssh -m hmac-sha2-256-etm@openssh.com,hmac-sha2-512-etm@openssh.com user@server.example.com
```

ប្រើតែ MAC ប្រភេទ encrypt-then-MAC។ ប្រើ `ssh -Q mac` ដើម្បីមើល MAC ដែលមាន។

### `-N`

មិនប្រតិបត្តិពាក្យបញ្ជានៅម៉ាស៊ីនពីចម្ងាយទេ។ វាមានប្រយោជន៍សម្រាប់គ្រាន់តែបញ្ជូនបន្ត port។ មើលការពិពណ៌នារបស់ `SessionType` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានលម្អិត។

#### ឧទាហរណ៍

```bash
ssh -N -L 6379:localhost:6379 user@server.example.com
```

បើកតែ tunnel ទៅ Redis ដោយគ្មាន shell។ ចុច Ctrl-C ដើម្បីបិទ។

### `-n`

បញ្ជូន stdin ពី `/dev/null` (តាមពិតគឺការពារមិនឱ្យអានពី stdin)។ ត្រូវប្រើ option នេះពេល **ssh** ដំណើរការក្នុង background។ ល្បិចទូទៅគឺប្រើវាដើម្បីដំណើរការកម្មវិធី X11 នៅលើម៉ាស៊ីនពីចម្ងាយ។ ឧទាហរណ៍ `ssh -n shadows.cs.hut.fi emacs &` នឹងចាប់ផ្តើម emacs នៅលើ shadows.cs.hut.fi ហើយការតភ្ជាប់ X11 នឹងត្រូវបញ្ជូនបន្តដោយស្វ័យប្រវត្តិតាមឆានែលដែលបានអ៊ិនគ្រីប។ កម្មវិធី **ssh** នឹងត្រូវដាក់ក្នុង background។ (វាមិនដំណើរការទេ ប្រសិនបើ **ssh** ត្រូវសួរពាក្យសម្ងាត់ ឬ passphrase សូមមើល option `-f` ផងដែរ។) មើលការពិពណ៌នារបស់ `StdinNull` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានលម្អិត។

#### ឧទាហរណ៍

```bash
while read -r host; do
  ssh -n "user@$host" uptime
done < hosts.txt
```

បើគ្មាន `-n` ទេ ssh នឹងស៊ីបន្ទាត់ដែលនៅសល់ក្នុង `hosts.txt` ហើយ loop ឈប់ក្រោយម៉ាស៊ីនទីមួយ។

### `-O ctl_cmd`

គ្រប់គ្រង master process នៃ connection multiplexing ដែលកំពុងដំណើរការ។ ពេលបញ្ជាក់ option `-O` នោះ argument `ctl_cmd` ត្រូវបានបកស្រាយ ហើយបញ្ជូនទៅ master process។ ពាក្យបញ្ជាដែលត្រឹមត្រូវគឺ៖ "check" (ពិនិត្យថា master process កំពុងដំណើរការ), "conninfo" (រាយការណ៍ព័ត៌មានអំពី master connection), "channels" (រាយការណ៍ព័ត៌មានអំពី channel ដែលកំពុងបើក), "forward" (ស្នើការបញ្ជូនបន្តដោយមិនប្រតិបត្តិពាក្យបញ្ជា), "cancel" (បោះបង់ការបញ្ជូនបន្ត), "proxy" (តភ្ជាប់ទៅ multiplexing master ដែលកំពុងដំណើរការក្នុងរបៀប proxy), "exit" (ស្នើឱ្យ master ចាកចេញ) និង "stop" (ស្នើឱ្យ master ឈប់ទទួលសំណើ multiplexing បន្ថែម)។

#### ឧទាហរណ៍

```bash
ssh -O check user@server.example.com
ssh -O forward -L 8080:localhost:80 user@server.example.com
ssh -O cancel -L 8080:localhost:80 user@server.example.com
ssh -O exit user@server.example.com
```

ពិនិត្យថា master នៅរស់ បន្ថែម port forward ទៅលើការតភ្ជាប់ដែលមានស្រាប់ ដក forward នោះចេញ ហើយបិទ master។ ទាមទារឱ្យ `ControlPath` ត្រូវបានកំណត់ក្នុង config ឬដោយ `-S`។

### `-o option`

អាចប្រើដើម្បីផ្តល់ option តាមទម្រង់ដែលប្រើក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ។ វាមានប្រយោជន៍សម្រាប់បញ្ជាក់ option ដែលគ្មាន flag បន្ទាត់ពាក្យបញ្ជាដាច់ដោយឡែក។ សម្រាប់ព័ត៌មានលម្អិតពេញលេញអំពី option និងតម្លៃរបស់វា សូមមើល ssh_config(5)។

#### ឧទាហរណ៍

```bash
ssh -o ConnectTimeout=5 -o ServerAliveInterval=30 user@server.example.com
```

បោះបង់បើតភ្ជាប់មិនបានក្នុង 5 វិនាទី ហើយផ្ញើ keepalive រៀងរាល់ 30 វិនាទី ដើម្បីកុំឱ្យ session ដាច់ពេលទំនេរ។

```bash
ssh -o StrictHostKeyChecking=accept-new user@203.0.113.10
```

ទទួលយក host key ថ្មីដោយស្វ័យប្រវត្តិ ប៉ុន្តែនៅតែបដិសេធ key ដែលបានផ្លាស់ប្តូរ (មានប្រយោជន៍ក្នុង script)។

### `-P tag`

បញ្ជាក់ឈ្មោះ tag ដែលអាចប្រើដើម្បីជ្រើសរើសការកំណត់រចនាសម្ព័ន្ធក្នុង ssh_config(5)។ មើល keyword `Tag` និង `Match` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
ssh -P work server.example.com
```

ជាមួយ config ខាងក្រោម tag `work` នឹងប្រើ key និង user សម្រាប់ការងារ៖

```
Match tagged work
    User alice
    IdentityFile ~/.ssh/work_ed25519
```

### `-p port`

port ដែលត្រូវតភ្ជាប់នៅលើម៉ាស៊ីនពីចម្ងាយ។ វាអាចបញ្ជាក់តាមម៉ាស៊ីននីមួយៗក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ។

#### ឧទាហរណ៍

```bash
ssh -p 2222 user@server.example.com
```

តភ្ជាប់តាម port 2222 ជំនួសឱ្យ port 22។

### `-Q query_option`

សួររក algorithm ដែលគាំទ្រដោយមុខងារមួយក្នុងចំណោមមុខងារខាងក្រោម៖ `cipher` (symmetric cipher ដែលគាំទ្រ), `cipher-auth` (symmetric cipher ដែលគាំទ្រ authenticated encryption), `help` (ពាក្យសួរដែលអាចប្រើជាមួយ flag `-Q`), `mac` (message integrity code ដែលគាំទ្រ), `kex` (algorithm key exchange), `key` (ប្រភេទ key), `key-ca-sign` (algorithm ហត្ថលេខា CA ដែលត្រឹមត្រូវសម្រាប់ certificate), `key-cert` (ប្រភេទ key របស់ certificate), `key-plain` (ប្រភេទ key ដែលមិនមែន certificate), `key-sig` (ប្រភេទ key និង algorithm ហត្ថលេខាទាំងអស់), `protocol-version` (កំណែ protocol SSH ដែលគាំទ្រ) និង `sig` (algorithm ហត្ថលេខាដែលគាំទ្រ)។ ម្យ៉ាងទៀត keyword ណាមួយពី ssh_config(5) ឬ sshd_config(5) ដែលទទួលបញ្ជី algorithm អាចប្រើជាឈ្មោះជំនួសសម្រាប់ `query_option` ដែលត្រូវគ្នា។

#### ឧទាហរណ៍

```bash
ssh -Q kex
ssh -Q key-sig
ssh -Q HostKeyAlgorithms
```

បង្ហាញ algorithm key exchange, ប្រភេទ key និងហត្ថលេខា ហើយបន្ទាត់ចុងក្រោយប្រើ keyword ពី ssh_config ជាឈ្មោះជំនួស។

### `-q`

របៀបស្ងាត់ (quiet mode)។ ធ្វើឱ្យសារព្រមាន និងសារវិនិច្ឆ័យភាគច្រើនមិនត្រូវបានបង្ហាញ។

#### ឧទាហរណ៍

```bash
ssh -q user@server.example.com 'cat /etc/hostname'
```

បង្ហាញតែលទ្ធផលពាក្យបញ្ជា ដោយគ្មានសារដូចជា banner ឬ "Connection closed"។

### `-R [bind_address:]port:host:hostport` / `-R [bind_address:]port:local_socket` / `-R remote_socket:host:hostport` / `-R remote_socket:local_socket` / `-R [bind_address:]port`

បញ្ជាក់ថាការតភ្ជាប់ទៅ port TCP ឬ Unix socket ដែលបានផ្តល់នៅលើម៉ាស៊ីនពីចម្ងាយ (server) ត្រូវបញ្ជូនបន្តមកខាងមូលដ្ឋាន។

វាដំណើរការដោយបង្កើត socket មួយដើម្បីស្តាប់ port TCP ឬ Unix socket នៅខាងម៉ាស៊ីនពីចម្ងាយ។ រាល់ពេលមានការតភ្ជាប់ទៅ port ឬ Unix socket នេះ ការតភ្ជាប់នឹងត្រូវបញ្ជូនបន្តតាមឆានែលសុវត្ថិភាព ហើយការតភ្ជាប់ត្រូវបានបង្កើតពីម៉ាស៊ីនមូលដ្ឋាន ទៅគោលដៅច្បាស់លាស់ដែលបញ្ជាក់ដោយ `host` port `hostport` ឬ `local_socket` ឬប្រសិនបើគ្មានគោលដៅច្បាស់លាស់ទេ **ssh** នឹងដើរតួជា SOCKS 4/5 proxy ហើយបញ្ជូនបន្តការតភ្ជាប់ទៅគោលដៅដែល SOCKS client នៅម៉ាស៊ីនពីចម្ងាយស្នើសុំ។

ការបញ្ជូនបន្ត port ក៏អាចកំណត់ក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។ privileged port អាចបញ្ជូនបន្តបានតែពេលចូលជា root នៅលើម៉ាស៊ីនពីចម្ងាយប៉ុណ្ណោះ។ អាសយដ្ឋាន IPv6 អាចបញ្ជាក់ដោយដាក់ក្នុងតង្កៀបជ្រុង។

តាមលំនាំដើម socket TCP ដែលស្តាប់នៅលើ server នឹងត្រូវ bind ទៅ loopback interface ប៉ុណ្ណោះ។ អាចផ្លាស់ប្តូរវាដោយបញ្ជាក់ `bind_address`។ `bind_address` ទទេ ឬអាសយដ្ឋាន `*` មានន័យថា socket ពីចម្ងាយគួរស្តាប់លើគ្រប់ interface។ ការបញ្ជាក់ `bind_address` ពីចម្ងាយនឹងជោគជ័យតែពេល option `GatewayPorts` របស់ server ត្រូវបានបើកប៉ុណ្ណោះ (មើល sshd_config(5))។

ប្រសិនបើ argument `port` ជា `0` នោះ port ស្តាប់នឹងត្រូវបែងចែកដោយស្វ័យប្រវត្តិនៅលើ server ហើយរាយការណ៍ទៅ client ពេលដំណើរការ។ ពេលប្រើជាមួយ `-O forward` port ដែលបានបែងចែកនឹងត្រូវបោះពុម្ពទៅ standard output។

#### ឧទាហរណ៍

```bash
ssh -N -R 8080:localhost:3000 user@server.example.com
```

`port:host:hostport`៖ អ្នកនៅលើ server ចូល `localhost:8080` ហើយទៅដល់ dev server របស់អ្នកនៅ port 3000។

```bash
ssh -N -R '*:8080:localhost:3000' user@server.example.com
```

`bind_address:port:host:hostport`៖ បើក port 8080 លើគ្រប់ interface របស់ server (ទាមទារ `GatewayPorts yes` នៅក្នុង sshd_config)។

```bash
ssh -N -R 2222:/var/run/agent.sock user@server.example.com
```

`port:local_socket`៖ ការតភ្ជាប់ទៅ port 2222 នៅលើ server ទៅដល់ Unix socket `/var/run/agent.sock` នៅម៉ាស៊ីនរបស់អ្នក។

```bash
ssh -N -R /tmp/dev.sock:localhost:3000 user@server.example.com
```

`remote_socket:host:hostport`៖ `curl --unix-socket /tmp/dev.sock http://x/` នៅលើ server ទៅដល់ port 3000 នៅម៉ាស៊ីនរបស់អ្នក។

```bash
ssh -N -R /tmp/agent.sock:"$SSH_AUTH_SOCK" user@server.example.com
```

`remote_socket:local_socket`៖ ចែក ssh-agent របស់អ្នកទៅ server ជា socket `/tmp/agent.sock`។

```bash
ssh -N -R 1080 user@server.example.com
```

`port` តែឯង៖ server ទទួលបាន SOCKS proxy នៅ `localhost:1080` ដែលចេញទៅ Internet តាមម៉ាស៊ីនរបស់អ្នក។

```bash
ssh -S ~/.ssh/cm-%r@%h:%p -O forward -R 0:localhost:3000 user@server.example.com
```

port `0`៖ server ជ្រើស port ទំនេរ ហើយ ssh បោះពុម្ពលេខ port នោះ។

### `-S ctl_path`

បញ្ជាក់ទីតាំងនៃ control socket សម្រាប់ការចែករំលែកការតភ្ជាប់ ឬខ្សែអក្សរ "none" ដើម្បីបិទការចែករំលែកការតភ្ជាប់។ មើលការពិពណ៌នារបស់ `ControlPath` និង `ControlMaster` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានលម្អិត។

#### ឧទាហរណ៍

```bash
ssh -S ~/.ssh/cm-%r@%h:%p user@server.example.com
ssh -S none user@server.example.com
```

បន្ទាត់ទីមួយប្រើ master connection ដែលមាន socket នៅផ្លូវនោះ។ បន្ទាត់ទីពីរបង្ខំការតភ្ជាប់ថ្មីដាច់ដោយឡែក ទោះបី config បើក `ControlMaster` ក៏ដោយ។

### `-s`

អាចប្រើដើម្បីស្នើហៅ subsystem នៅលើប្រព័ន្ធពីចម្ងាយ។ subsystem ជួយសម្រួលការប្រើ SSH ជាមធ្យោបាយដឹកជញ្ជូនសុវត្ថិភាពសម្រាប់កម្មវិធីផ្សេងទៀត (ឧ. sftp(1))។ subsystem ត្រូវបានបញ្ជាក់ជាពាក្យបញ្ជាពីចម្ងាយ។ មើលការពិពណ៌នារបស់ `SessionType` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានលម្អិត។

#### ឧទាហរណ៍

```bash
ssh -s user@server.example.com sftp
```

ហៅ subsystem `sftp` ដោយផ្ទាល់ ដែលជាអ្វីដែល sftp(1) ធ្វើនៅខាងក្រោយ។

### `-T`

បិទការបែងចែក pseudo-terminal។

#### ឧទាហរណ៍

```bash
ssh -T git@github.com
```

សាកល្បង key ជាមួយ GitHub ដោយមិនស្នើ terminal ដែល GitHub មិនផ្តល់ឱ្យ។

### `-t`

បង្ខំការបែងចែក pseudo-terminal។ វាអាចប្រើដើម្បីប្រតិបត្តិកម្មវិធីណាមួយដែលផ្អែកលើអេក្រង់នៅលើម៉ាស៊ីនពីចម្ងាយ ដែលអាចមានប្រយោជន៍ខ្លាំង ឧ. ពេលបង្កើតសេវាកម្មម៉ឺនុយ។ option `-t` ច្រើនបង្ខំការបែងចែក tty ទោះបី **ssh** គ្មាន tty មូលដ្ឋានក៏ដោយ។

#### ឧទាហរណ៍

```bash
ssh -t user@server.example.com htop
ssh -t user@server.example.com sudo systemctl restart nginx
```

`htop` និង `sudo` ត្រូវការ terminal ពិតប្រាកដ ដើម្បីបង្ហាញអេក្រង់ ឬសួរពាក្យសម្ងាត់។

```bash
echo | ssh -tt user@server.example.com top -b -n 1
```

`-tt` បង្ខំ tty ទោះបី stdin មិនមែនជា terminal ក៏ដោយ។

### `-V`

បង្ហាញលេខកំណែ ហើយចាកចេញ។

#### ឧទាហរណ៍

```bash
ssh -V
```

បង្ហាញកំណែ OpenSSH និង library crypto ឧ. `OpenSSH_10.5p1, LibreSSL 3.3.6`។

### `-v`

របៀបលម្អិត (verbose mode)។ ធ្វើឱ្យ **ssh** បោះពុម្ពសារ debug អំពីដំណើរការរបស់វា។ វាមានប្រយោជន៍ក្នុងការដោះស្រាយបញ្ហាការតភ្ជាប់ ការផ្ទៀងផ្ទាត់ និងការកំណត់រចនាសម្ព័ន្ធ។ option `-v` ច្រើនបង្កើនកម្រិតលម្អិត។ អតិបរមាគឺ 3។

#### ឧទាហរណ៍

```bash
ssh -v user@server.example.com
ssh -vvv user@server.example.com 2>&1 | grep -i 'offering\|authentications'
```

បន្ទាត់ទីមួយបង្ហាញជំហានតភ្ជាប់។ បន្ទាត់ទីពីរមើលថា key មួយណាត្រូវបានផ្តល់ ហើយ server ទទួលយកវិធីផ្ទៀងផ្ទាត់មួយណា។

### `-W host:port`

ស្នើឱ្យ standard input និង output នៅលើ client ត្រូវបញ្ជូនបន្តទៅ `host` លើ `port` តាមឆានែលសុវត្ថិភាព។ វាបញ្ជាក់ `-N`, `-T`, `ExitOnForwardFailure` និង `ClearAllForwardings` ទោះបីអាចផ្លាស់ប្តូរពួកវាក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ ឬដោយប្រើ option `-o` នៅលើបន្ទាត់ពាក្យបញ្ជាក៏ដោយ។

#### ឧទាហរណ៍

```bash
ssh -o ProxyCommand='ssh -W %h:%p user@bastion.example.com' user@10.0.0.5
```

ប្រើ bastion ជា proxy ដើម្បីទៅដល់ `10.0.0.5` (វិធីចាស់មុនមាន `-J`)។

### `-w local_tun[:remote_tun]`

ស្នើការបញ្ជូនបន្ត tunnel device ដោយប្រើ device tun(4) ដែលបានបញ្ជាក់ រវាង client (`local_tun`) និង server (`remote_tun`)។

device អាចបញ្ជាក់ដោយលេខ ID ឬ keyword "any" ដែលប្រើ tunnel device ទំនេរបន្ទាប់។ ប្រសិនបើមិនបញ្ជាក់ `remote_tun` វានឹងជា "any" តាមលំនាំដើម។ មើល directive `Tunnel` និង `TunnelDevice` ក្នុង ssh_config(5) ផងដែរ។

ប្រសិនបើ directive `Tunnel` មិនត្រូវបានកំណត់ វានឹងត្រូវកំណត់ជារបៀប tunnel លំនាំដើម ដែលជា "point-to-point"។ ប្រសិនបើចង់បានរបៀបបញ្ជូនបន្ត `Tunnel` ផ្សេង នោះគួរបញ្ជាក់វាមុន `-w`។

#### ឧទាហរណ៍

```bash
sudo ssh -w 0:1 root@server.example.com
sudo ssh -o Tunnel=ethernet -w any root@server.example.com
```

បន្ទាត់ទីមួយភ្ជាប់ `tun0` មូលដ្ឋានទៅ `tun1` នៅលើ server (មើលផ្នែក SSH-BASED VIRTUAL PRIVATE NETWORKS)។ បន្ទាត់ទីពីរប្រើរបៀប ethernet ហើយជ្រើស device ទំនេរ ដោយ `-o Tunnel` ដាក់មុន `-w`។

### `-X`

បើកការបញ្ជូនបន្ត X11។ វាក៏អាចបញ្ជាក់តាមម៉ាស៊ីននីមួយៗក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធបានដែរ។

គួរបើកការបញ្ជូនបន្ត X11 ដោយប្រុងប្រយ័ត្ន។ អ្នកប្រើដែលអាចរំលងសិទ្ធិឯកសារនៅលើម៉ាស៊ីនពីចម្ងាយ (សម្រាប់មូលដ្ឋានទិន្នន័យ X authorization របស់អ្នកប្រើ) អាចចូលប្រើ X11 display មូលដ្ឋានតាមការតភ្ជាប់ដែលបានបញ្ជូនបន្ត។ បន្ទាប់មកអ្នកវាយប្រហារអាចធ្វើសកម្មភាពដូចជាការតាមដានការចុចក្តារចុច។

ដោយហេតុនេះ ការបញ្ជូនបន្ត X11 ត្រូវស្ថិតក្រោមការរឹតបន្តឹងរបស់ X11 SECURITY extension តាមលំនាំដើម។ មើល option `ssh -Y` និង directive `ForwardX11Trusted` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
ssh -X user@server.example.com xclock
```

បង្ហាញបង្អួច `xclock` ដែលដំណើរការលើ server នៅលើអេក្រង់របស់អ្នក (ទាមទារ XQuartz លើ macOS)។

### `-x`

បិទការបញ្ជូនបន្ត X11។

#### ឧទាហរណ៍

```bash
ssh -x user@server.example.com
```

បិទ X11 សម្រាប់ការតភ្ជាប់នេះ ទោះបី config កំណត់ `ForwardX11 yes` ក៏ដោយ។

### `-Y`

បើកការបញ្ជូនបន្ត X11 ដែលទុកចិត្ត (trusted)។ ការបញ្ជូនបន្ត X11 ដែលទុកចិត្តមិនស្ថិតក្រោមការគ្រប់គ្រងរបស់ X11 SECURITY extension ទេ។

#### ឧទាហរណ៍

```bash
ssh -Y user@server.example.com gimp
```

ប្រើពេលកម្មវិធីដូចជា `gimp` ដំណើរការមិនត្រឹមត្រូវក្រោម `-X` ហើយអ្នកទុកចិត្ត server នោះ។

### `-y`

ផ្ញើព័ត៌មាន log ដោយប្រើ module ប្រព័ន្ធ syslog(3)។ តាមលំនាំដើម ព័ត៌មាននេះត្រូវបានផ្ញើទៅ stderr។

#### ឧទាហរណ៍

```bash
ssh -y -f -N -L 5432:localhost:5432 user@server.example.com
```

tunnel ក្នុង background គ្មាន terminal ដើម្បីបង្ហាញកំហុស ដូច្នេះផ្ញើ log ទៅ syslog ជំនួសវិញ។

### `-Z`

រាយបញ្ជី public key ដែលនឹងត្រូវសាកល្បងសម្រាប់ការផ្ទៀងផ្ទាត់ទៅ `destination` ដែលបានបញ្ជាក់ តាមលំដាប់អាទិភាព ហើយចាកចេញ។

#### ឧទាហរណ៍

```bash
ssh -Z user@server.example.com
```

មើលថា key មួយណានឹងត្រូវផ្តល់មុន ដោយមិនតភ្ជាប់ មានប្រយោជន៍ពេល server បដិសេធដោយ "Too many authentication failures"។

**ssh** អាចទទួលទិន្នន័យកំណត់រចនាសម្ព័ន្ធបន្ថែមពីឯកសារកំណត់រចនាសម្ព័ន្ធសម្រាប់អ្នកប្រើម្នាក់ៗ និងឯកសារកំណត់រចនាសម្ព័ន្ធសម្រាប់ប្រព័ន្ធទាំងមូល។ ទម្រង់ឯកសារ និង option កំណត់រចនាសម្ព័ន្ធត្រូវបានពិពណ៌នាក្នុង ssh_config(5)។

## AUTHENTICATION — ការផ្ទៀងផ្ទាត់អត្តសញ្ញាណ

OpenSSH SSH client គាំទ្រ SSH protocol 2។

វិធីសាស្ត្រផ្ទៀងផ្ទាត់ដែលមានគឺ៖ ការផ្ទៀងផ្ទាត់ផ្អែកលើ GSSAPI, ការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីន (host-based), ការផ្ទៀងផ្ទាត់ដោយ public key, ការផ្ទៀងផ្ទាត់ keyboard-interactive និងការផ្ទៀងផ្ទាត់ដោយពាក្យសម្ងាត់។ វិធីសាស្ត្រផ្ទៀងផ្ទាត់ត្រូវបានសាកល្បងតាមលំដាប់ខាងលើ ទោះបីអាចប្រើ `PreferredAuthentications` ដើម្បីប្តូរលំដាប់លំនាំដើមក៏ដោយ។

#### ឧទាហរណ៍

```bash
ssh -o PreferredAuthentications=password user@server.example.com
```

រំលង key ហើយសួរពាក្យសម្ងាត់ភ្លាម។

ការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីនដំណើរការដូចខាងក្រោម៖ ប្រសិនបើម៉ាស៊ីនដែលអ្នកប្រើចូលមកពី ត្រូវបានរាយក្នុង `/etc/hosts.equiv` ឬ `/etc/shosts.equiv` នៅលើម៉ាស៊ីនពីចម្ងាយ ហើយអ្នកប្រើមិនមែនជា root ហើយឈ្មោះអ្នកប្រើដូចគ្នានៅសងខាង ឬប្រសិនបើឯកសារ `~/.rhosts` ឬ `~/.shosts` មាននៅក្នុងថតផ្ទះរបស់អ្នកប្រើនៅលើម៉ាស៊ីនពីចម្ងាយ ហើយមានបន្ទាត់ដែលមានឈ្មោះម៉ាស៊ីន client និងឈ្មោះអ្នកប្រើនៅលើម៉ាស៊ីននោះ នោះអ្នកប្រើត្រូវបានពិចារណាសម្រាប់ការចូល។ លើសពីនេះ server ត្រូវតែអាចផ្ទៀងផ្ទាត់ host key របស់ client (មើលការពិពណ៌នារបស់ `/etc/ssh/ssh_known_hosts` និង `~/.ssh/known_hosts` ខាងក្រោម) ទើបការចូលត្រូវបានអនុញ្ញាត។ វិធីសាស្ត្រផ្ទៀងផ្ទាត់នេះបិទចន្លោះប្រហោងសុវត្ថិភាពដែលបណ្តាលមកពី IP spoofing, DNS spoofing និង routing spoofing។ [ចំណាំសម្រាប់អ្នកគ្រប់គ្រង៖ `/etc/hosts.equiv`, `~/.rhosts` និង protocol rlogin/rsh ជាទូទៅ គឺមិនមានសុវត្ថិភាពពីធម្មជាតិ ហើយគួរបិទប្រសិនបើចង់បានសុវត្ថិភាព។]

#### ឧទាហរណ៍

```bash
ssh -o HostbasedAuthentication=yes user@server.example.com
```

ស្នើ host-based authentication (ទាមទារ `EnableSSHKeysign yes` នៅលើ client និង `HostbasedAuthentication yes` នៅលើ server)។

ការផ្ទៀងផ្ទាត់ដោយ public key ដំណើរការដូចខាងក្រោម៖ គ្រោងការណ៍នេះផ្អែកលើ public-key cryptography ដោយប្រើប្រព័ន្ធគ្រីប ដែលការអ៊ិនគ្រីប និងការឌិគ្រីបធ្វើដោយ key ដាច់ដោយឡែក ហើយមិនអាចទាញ key ឌិគ្រីបពី key អ៊ិនគ្រីបបានទេ។ គំនិតគឺថា អ្នកប្រើម្នាក់ៗបង្កើតគូ key public/private សម្រាប់គោលបំណងផ្ទៀងផ្ទាត់។ server ស្គាល់ public key ហើយមានតែអ្នកប្រើទេដែលស្គាល់ private key។ **ssh** អនុវត្ត protocol ផ្ទៀងផ្ទាត់ដោយ public key ដោយស្វ័យប្រវត្តិ ដោយប្រើ algorithm មួយក្នុងចំណោម ECDSA, Ed25519 ឬ RSA។

ឯកសារ `~/.ssh/authorized_keys` រាយបញ្ជី public key ដែលត្រូវបានអនុញ្ញាតសម្រាប់ការចូល។ ពេលអ្នកប្រើចូល កម្មវិធី **ssh** ប្រាប់ server ថាវាចង់ប្រើគូ key មួយណាសម្រាប់ការផ្ទៀងផ្ទាត់។ client បញ្ជាក់ថាវាមានសិទ្ធិចូលប្រើ private key ហើយ server ពិនិត្យថា public key ដែលត្រូវគ្នាត្រូវបានអនុញ្ញាតឱ្យទទួលយកគណនីនោះ។

server អាចជូនដំណឹងទៅ client អំពីកំហុសដែលរារាំងការផ្ទៀងផ្ទាត់ដោយ public key មិនឱ្យជោគជ័យ បន្ទាប់ពីការផ្ទៀងផ្ទាត់បានបញ្ចប់ដោយប្រើវិធីសាស្ត្រផ្សេង។ កំហុសទាំងនេះអាចមើលបានដោយបង្កើន `LogLevel` ទៅ DEBUG ឬខ្ពស់ជាងនេះ (ឧ. ដោយប្រើ flag `-v`)។

#### ឧទាហរណ៍

```bash
ssh -v user@server.example.com 2>&1 | grep -i 'publickey'
```

ពេល key មិនដំណើរការ ហើយ ssh ធ្លាក់ទៅសួរពាក្យសម្ងាត់ មើលសារ publickey ដើម្បីដឹងមូលហេតុ។

អ្នកប្រើបង្កើតគូ key របស់ខ្លួនដោយដំណើរការ ssh-keygen(1)។ វារក្សាទុក private key ក្នុង `~/.ssh/id_ecdsa` (ECDSA), `~/.ssh/id_ecdsa_sk` (ECDSA ដែលរក្សាលើ authenticator), `~/.ssh/id_ed25519` (Ed25519), `~/.ssh/id_ed25519_sk` (Ed25519 ដែលរក្សាលើ authenticator), `~/.ssh/id_mldsa44_ed25519` (MLDSA44-ED25519) ឬ `~/.ssh/id_rsa` (RSA) ហើយរក្សាទុក public key ក្នុង `~/.ssh/id_ecdsa.pub` (ECDSA), `~/.ssh/id_ecdsa_sk.pub` (ECDSA ដែលរក្សាលើ authenticator), `~/.ssh/id_ed25519.pub` (Ed25519), `~/.ssh/id_ed25519_sk.pub` (Ed25519 ដែលរក្សាលើ authenticator), `~/.ssh/id_mldsa44_ed25519.pub` (MLDSA44-ED25519) ឬ `~/.ssh/id_rsa.pub` (RSA) នៅក្នុងថតផ្ទះរបស់អ្នកប្រើ។ បន្ទាប់មកអ្នកប្រើគួរចម្លង public key ទៅ `~/.ssh/authorized_keys` នៅក្នុងថតផ្ទះរបស់ខ្លួននៅលើម៉ាស៊ីនពីចម្ងាយ។ ឯកសារ `authorized_keys` ត្រូវគ្នានឹងឯកសារ `~/.rhosts` ធម្មតា ហើយមាន key មួយក្នុងមួយបន្ទាត់ ទោះបីបន្ទាត់អាចវែងខ្លាំងក៏ដោយ។ បន្ទាប់ពីនេះ អ្នកប្រើអាចចូលដោយមិនចាំបាច់ផ្តល់ពាក្យសម្ងាត់។

#### ឧទាហរណ៍

```bash
ssh-keygen -t ed25519 -C "user@laptop"
ssh-copy-id -i ~/.ssh/id_ed25519.pub user@server.example.com
ssh user@server.example.com
```

បង្កើត key Ed25519 ចម្លង public key ទៅ `~/.ssh/authorized_keys` នៅលើ server រួចចូលដោយគ្មានពាក្យសម្ងាត់។

```bash
cat ~/.ssh/id_ed25519.pub | ssh user@server.example.com 'mkdir -p ~/.ssh && chmod 700 ~/.ssh && cat >> ~/.ssh/authorized_keys'
```

វិធីដដែលនេះ ពេលម៉ាស៊ីនគ្មាន `ssh-copy-id`។

វ៉ារ្យ៉ង់មួយនៃការផ្ទៀងផ្ទាត់ដោយ public key មានក្នុងទម្រង់ជាការផ្ទៀងផ្ទាត់ដោយ certificate៖ ជំនួសឱ្យសំណុំ key public/private គេប្រើ certificate ដែលបានចុះហត្ថលេខា។ វាមានគុណសម្បត្តិថា certification authority ដែលទុកចិត្តតែមួយ អាចប្រើជំនួសឱ្យ key public/private ជាច្រើន។ មើលផ្នែក CERTIFICATES នៃ ssh-keygen(1) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
ssh-keygen -s ca_key -I alice -n user -V +52w ~/.ssh/id_ed25519.pub
ssh user@server.example.com
```

CA ចុះហត្ថលេខាលើ public key ដើម្បីបង្កើត `~/.ssh/id_ed25519-cert.pub` ដែល ssh ផ្ទុកដោយស្វ័យប្រវត្តិ។ server ត្រូវទុកចិត្ត CA តាម `TrustedUserCAKeys`។

វិធីងាយស្រួលបំផុតក្នុងការប្រើការផ្ទៀងផ្ទាត់ដោយ public key ឬ certificate អាចជាការប្រើ authentication agent។ មើល ssh-agent(1) និង (ជាជម្រើស) directive `AddKeysToAgent` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
eval "$(ssh-agent -s)"
ssh-add ~/.ssh/id_ed25519
ssh user@server.example.com
```

វាយ passphrase តែម្តងពេល `ssh-add` បន្ទាប់មកការតភ្ជាប់ទាំងអស់ប្រើ key ពី agent។

ការផ្ទៀងផ្ទាត់ keyboard-interactive ដំណើរការដូចខាងក្រោម៖ server ផ្ញើអត្ថបទ "challenge" ណាមួយ ហើយសួររកចម្លើយ ប្រហែលជាច្រើនដង។ ឧទាហរណ៍នៃការផ្ទៀងផ្ទាត់ keyboard-interactive រួមមាន BSD Authentication (មើល login.conf(5)) និង PAM (ប្រព័ន្ធខ្លះដែលមិនមែន OpenBSD)។

#### ឧទាហរណ៍

```bash
ssh -o PreferredAuthentications=keyboard-interactive user@server.example.com
```

ប្រើពេល server ទាមទារ OTP ឬ 2FA តាម PAM ដែល server សួរពាក្យសម្ងាត់ និងលេខកូដជាបន្តបន្ទាប់។

ជាចុងក្រោយ ប្រសិនបើវិធីសាស្ត្រផ្ទៀងផ្ទាត់ផ្សេងបរាជ័យ **ssh** នឹងសួរអ្នកប្រើរកពាក្យសម្ងាត់។ ពាក្យសម្ងាត់ត្រូវបានផ្ញើទៅម៉ាស៊ីនពីចម្ងាយដើម្បីពិនិត្យ ប៉ុន្តែដោយសារការទំនាក់ទំនងទាំងអស់ត្រូវបានអ៊ិនគ្រីប អ្នកដែលស្តាប់លើបណ្តាញមិនអាចមើលឃើញពាក្យសម្ងាត់បានទេ។

**ssh** រក្សា និងពិនិត្យមូលដ្ឋានទិន្នន័យដែលមានព័ត៌មានសម្គាល់សម្រាប់គ្រប់ម៉ាស៊ីនដែលវាធ្លាប់ប្រើជាមួយដោយស្វ័យប្រវត្តិ។ host key ត្រូវបានរក្សាទុកក្នុង `~/.ssh/known_hosts` នៅក្នុងថតផ្ទះរបស់អ្នកប្រើ។ លើសពីនេះ ឯកសារ `/etc/ssh/ssh_known_hosts` ត្រូវបានពិនិត្យដោយស្វ័យប្រវត្តិសម្រាប់ម៉ាស៊ីនដែលស្គាល់។ ម៉ាស៊ីនថ្មីណាមួយត្រូវបានបន្ថែមទៅឯកសាររបស់អ្នកប្រើដោយស្វ័យប្រវត្តិ។ ប្រសិនបើព័ត៌មានសម្គាល់របស់ម៉ាស៊ីនណាមួយផ្លាស់ប្តូរ **ssh** នឹងព្រមានអំពីរឿងនេះ ហើយបិទការផ្ទៀងផ្ទាត់ដោយពាក្យសម្ងាត់ ដើម្បីការពារការក្លែងបន្លំ server ឬការវាយប្រហារ man-in-the-middle ដែលបើមិនដូច្នោះទេ អាចត្រូវបានប្រើដើម្បីគេចពីការអ៊ិនគ្រីប។ option `StrictHostKeyChecking` អាចប្រើដើម្បីគ្រប់គ្រងការចូលទៅម៉ាស៊ីនដែល host key មិនស្គាល់ ឬបានផ្លាស់ប្តូរ។

#### ឧទាហរណ៍

```bash
ssh-keygen -R server.example.com
ssh user@server.example.com
```

បន្ទាប់ពី server ត្រូវបានដំឡើងឡើងវិញ ហើយអ្នកបានផ្ទៀងផ្ទាត់ fingerprint ថ្មីរួច លុប key ចាស់ពី `~/.ssh/known_hosts` ហើយតភ្ជាប់ម្តងទៀតដើម្បីរក្សាទុក key ថ្មី។

ពេលអត្តសញ្ញាណរបស់អ្នកប្រើត្រូវបាន server ទទួលយក server នឹងប្រតិបត្តិពាក្យបញ្ជាដែលបានផ្តល់ក្នុង session មិនអន្តរកម្ម ឬប្រសិនបើគ្មានពាក្យបញ្ជាត្រូវបានបញ្ជាក់ទេ នឹងចូលទៅម៉ាស៊ីន ហើយផ្តល់ shell ធម្មតាដល់អ្នកប្រើជា session អន្តរកម្ម។ ការទំនាក់ទំនងទាំងអស់ជាមួយពាក្យបញ្ជា ឬ shell ពីចម្ងាយនឹងត្រូវអ៊ិនគ្រីបដោយស្វ័យប្រវត្តិ។

ប្រសិនបើ session អន្តរកម្មត្រូវបានស្នើ **ssh** តាមលំនាំដើមនឹងស្នើ pseudo-terminal (pty) សម្រាប់ session អន្តរកម្មតែពេល client មាន pty ប៉ុណ្ណោះ។ flag `-T` និង `-t` អាចប្រើដើម្បីផ្លាស់ប្តូរឥរិយាបថនេះ។

ប្រសិនបើ pseudo-terminal ត្រូវបានបែងចែក អ្នកប្រើអាចប្រើតួអក្សរ escape ដែលបានកត់សម្គាល់ខាងក្រោម។

ប្រសិនបើគ្មាន pseudo-terminal ត្រូវបានបែងចែកទេ session គឺថ្លា ហើយអាចប្រើដើម្បីផ្ទេរទិន្នន័យ binary ដោយភាពជឿជាក់។ លើប្រព័ន្ធភាគច្រើន ការកំណត់តួអក្សរ escape ទៅ "none" ក៏នឹងធ្វើឱ្យ session ថ្លាដែរ ទោះបីប្រើ tty ក៏ដោយ។

#### ឧទាហរណ៍

```bash
tar czf - ./site | ssh user@server.example.com 'tar xzf - -C /var/www'
```

គ្មាន pty ពីព្រោះ stdin ជា pipe ដូច្នេះទិន្នន័យ binary របស់ tar ឆ្លងកាត់ដោយមិនខូច។

session បញ្ចប់ពេលពាក្យបញ្ជា ឬ shell នៅលើម៉ាស៊ីនពីចម្ងាយចាកចេញ ហើយការតភ្ជាប់ X11 និង TCP ទាំងអស់ត្រូវបានបិទ។

## ESCAPE CHARACTERS — តួអក្សរ Escape

ពេល pseudo-terminal ត្រូវបានស្នើ **ssh** គាំទ្រមុខងារមួយចំនួនតាមរយៈការប្រើតួអក្សរ escape។

តួអក្សរ tilde តែមួយអាចផ្ញើជា `~~` ឬដោយដាក់តួអក្សរណាមួយក្រោយ tilde ដែលមិនមែនជាតួអក្សរដែលពិពណ៌នាខាងក្រោម។ តួអក្សរ escape ត្រូវតែនៅក្រោយ newline ជានិច្ច ទើបត្រូវបានបកស្រាយថាពិសេស។ តួអក្សរ escape អាចប្តូរក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធដោយប្រើ directive `EscapeChar` ឬនៅលើបន្ទាត់ពាក្យបញ្ជាដោយ option `-e`។

escape ដែលគាំទ្រ (សន្មតថាប្រើ `~` លំនាំដើម) មានដូចខាងក្រោម។ ចុច Enter មុនសិន រួចទើបវាយ escape។

### `~.`

ផ្តាច់ការតភ្ជាប់។

#### ឧទាហរណ៍

```
Enter ~ .
```

បិទ session ដែលគាំង (ឧ. ពេលបណ្តាញដាច់ ហើយ terminal លែងឆ្លើយតប)។

### `~^Z`

ដាក់ **ssh** ទៅ background។

#### ឧទាហរណ៍

```
Enter ~ Ctrl-Z
fg
```

ផ្អាក ssh ដើម្បីត្រលប់ទៅ shell មូលដ្ឋាន រួចវាយ `fg` ដើម្បីត្រលប់ទៅ session វិញ។

### `~#`

រាយបញ្ជីការតភ្ជាប់ដែលបានបញ្ជូនបន្ត។

#### ឧទាហរណ៍

```
Enter ~ #
```

មើលថាការតភ្ជាប់មួយណាកំពុងប្រើ port forward របស់ session នេះ។

### `~&`

ដាក់ **ssh** ទៅ background ពេល logout នៅពេលរង់ចាំការតភ្ជាប់ដែលបានបញ្ជូនបន្ត / session X11 បញ្ចប់។

#### ឧទាហរណ៍

```
exit
Enter ~ &
```

ពេល `exit` ហើយ ssh នៅរង់ចាំ tunnel ដែលកំពុងប្រើ វាយ `~&` ដើម្បីទទួលបាន terminal វិញ ខណៈ tunnel បន្តដំណើរការ។

### `~?`

បង្ហាញបញ្ជីតួអក្សរ escape។

#### ឧទាហរណ៍

```
Enter ~ ?
```

បង្ហាញ escape ទាំងអស់ដែល client របស់អ្នកគាំទ្រ។

### `~B`

ផ្ញើ BREAK ទៅប្រព័ន្ធពីចម្ងាយ (មានប្រយោជន៍តែពេលភាគីម្ខាងទៀតគាំទ្រវា)។

#### ឧទាហរណ៍

```
Enter ~ B
```

ផ្ញើ BREAK ទៅ serial console ដែលភ្ជាប់តាម console server ឧ. ដើម្បីចូល ROMMON របស់ router។

### `~C`

បើកបន្ទាត់ពាក្យបញ្ជា។ បច្ចុប្បន្នវាអនុញ្ញាតឱ្យបន្ថែមការបញ្ជូនបន្ត port ដោយប្រើ option `-L`, `-R` និង `-D` (មើលខាងលើ)។ វាក៏អនុញ្ញាតឱ្យបោះបង់ការបញ្ជូនបន្ត port ដែលមានស្រាប់ ដោយប្រើ `-KL[bind_address:]port` សម្រាប់មូលដ្ឋាន `-KR[bind_address:]port` សម្រាប់ពីចម្ងាយ និង `-KD[bind_address:]port` សម្រាប់ការបញ្ជូនបន្ត port បែប dynamic។ `!command` អនុញ្ញាតឱ្យអ្នកប្រើប្រតិបត្តិពាក្យបញ្ជាមូលដ្ឋាន ប្រសិនបើ option `PermitLocalCommand` ត្រូវបានបើកក្នុង ssh_config(5)។ ជំនួយមូលដ្ឋានអាចរកបានដោយប្រើ option `-h`។

#### ឧទាហរណ៍

```
Enter ~ C
ssh> -L 8080:localhost:80
Forwarding port.
```

បន្ថែម local forward ទៅ session ដែលកំពុងបើក ដោយមិនចាំបាច់តភ្ជាប់ឡើងវិញ។

```
Enter ~ C
ssh> -KL 8080
Canceled forwarding.
```

ដក forward នោះចេញវិញ។

### `~I`

បង្ហាញព័ត៌មានអំពីការតភ្ជាប់ SSH បច្ចុប្បន្ន។

#### ឧទាហរណ៍

```
Enter ~ I
```

មើល cipher, kex និងព័ត៌មានការតភ្ជាប់ផ្សេងទៀតរបស់ session នេះ។

### `~R`

ស្នើការប្តូរ key ថ្មី (rekeying) នៃការតភ្ជាប់ (មានប្រយោជន៍តែពេលភាគីម្ខាងទៀតគាំទ្រវា)។

#### ឧទាហរណ៍

```
Enter ~ R
```

បង្ខំឱ្យបង្កើត session key ថ្មីលើការតភ្ជាប់ដែលបើកយូរ។

### `~V` / `~v`

`~V` បន្ថយកម្រិតលម្អិត (`LogLevel`) ពេលកំហុសកំពុងត្រូវសរសេរទៅ stderr។

`~v` បង្កើនកម្រិតលម្អិត (`LogLevel`) ពេលកំហុសកំពុងត្រូវសរសេរទៅ stderr។

#### ឧទាហរណ៍

```
Enter ~ v
Enter ~ V
```

បើក debug log ពេល session មានបញ្ហា ដោយមិនចាំបាច់តភ្ជាប់ឡើងវិញជាមួយ `-v` រួចបិទវាវិញពេលរួចរាល់។

## TCP FORWARDING — ការបញ្ជូនបន្ត TCP

ការបញ្ជូនបន្តការតភ្ជាប់ TCP ណាមួយតាមឆានែលសុវត្ថិភាព អាចបញ្ជាក់នៅលើបន្ទាត់ពាក្យបញ្ជា ឬក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ។ ការប្រើប្រាស់មួយនៃការបញ្ជូនបន្ត TCP គឺការតភ្ជាប់សុវត្ថិភាពទៅ mail server ហើយមួយទៀតគឺការឆ្លងកាត់ firewall។

ក្នុងឧទាហរណ៍ខាងក្រោម យើងមើលការអ៊ិនគ្រីបការទំនាក់ទំនងសម្រាប់ IRC client ទោះបី IRC server ដែលវាតភ្ជាប់មិនគាំទ្រការទំនាក់ទំនងដែលបានអ៊ិនគ្រីបដោយផ្ទាល់ក៏ដោយ។ វាដំណើរការដូចខាងក្រោម៖ អ្នកប្រើតភ្ជាប់ទៅម៉ាស៊ីនពីចម្ងាយដោយប្រើ **ssh** ដោយបញ្ជាក់ port ដែលត្រូវប្រើដើម្បីបញ្ជូនបន្តការតភ្ជាប់។ បន្ទាប់ពីនោះ អាចចាប់ផ្តើមកម្មវិធីនៅក្នុងម៉ាស៊ីន ហើយ **ssh** នឹងអ៊ិនគ្រីប និងបញ្ជូនបន្តការតភ្ជាប់ទៅ server ពីចម្ងាយ។

ឧទាហរណ៍ខាងក្រោមធ្វើ tunnel session IRC ពី client ទៅ IRC server នៅ "server.example.com" ដោយចូល channel "#users" ឈ្មោះហៅ "pinky" ដោយប្រើ port IRC ស្តង់ដារ 6667៖

```
$ ssh -f -L 6667:localhost:6667 server.example.com sleep 10
$ irc -c '#users' pinky IRC/127.0.0.1
```

option `-f` ដាក់ **ssh** ទៅ background ហើយពាក្យបញ្ជាពីចម្ងាយ "sleep 10" ត្រូវបានបញ្ជាក់ ដើម្បីផ្តល់ពេលមួយរយៈ (10 វិនាទី ក្នុងឧទាហរណ៍) ដើម្បីចាប់ផ្តើមកម្មវិធីដែលនឹងប្រើ tunnel។ ប្រសិនបើគ្មានការតភ្ជាប់ណាត្រូវបានបង្កើតក្នុងរយៈពេលដែលបានបញ្ជាក់ **ssh** នឹងចាកចេញ។

#### ឧទាហរណ៍

```bash
ssh -f -L 3307:localhost:3306 user@server.example.com sleep 10
mysql -h 127.0.0.1 -P 3307 -u app -p
```

ល្បិច `sleep 10` ដដែលជាមួយ MySQL៖ tunnel នៅបើកដរាបណា `mysql` នៅតភ្ជាប់ ហើយបិទខ្លួនឯងពេល `mysql` ចាកចេញ។

## X11 FORWARDING — ការបញ្ជូនបន្ត X11

ប្រសិនបើអថេរ `ForwardX11` ត្រូវបានកំណត់ជា "yes" (ឬមើលការពិពណ៌នារបស់ option `-X`, `-x` និង `-Y` ខាងលើ) ហើយអ្នកប្រើកំពុងប្រើ X11 (អថេរបរិស្ថាន `DISPLAY` ត្រូវបានកំណត់) ការតភ្ជាប់ទៅ X11 display នឹងត្រូវបញ្ជូនបន្តទៅខាងម៉ាស៊ីនពីចម្ងាយដោយស្វ័យប្រវត្តិ តាមរបៀបដែលកម្មវិធី X11 ណាមួយដែលចាប់ផ្តើមពី shell (ឬពាក្យបញ្ជា) នឹងឆ្លងកាត់ឆានែលដែលបានអ៊ិនគ្រីប ហើយការតភ្ជាប់ទៅ X server ពិតប្រាកដនឹងត្រូវបង្កើតពីម៉ាស៊ីនមូលដ្ឋាន។ អ្នកប្រើមិនគួរកំណត់ `DISPLAY` ដោយដៃទេ។ ការបញ្ជូនបន្តការតភ្ជាប់ X11 អាចកំណត់នៅលើបន្ទាត់ពាក្យបញ្ជា ឬក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធ។

តម្លៃ `DISPLAY` ដែលកំណត់ដោយ **ssh** នឹងចង្អុលទៅម៉ាស៊ីន server ប៉ុន្តែមានលេខ display ធំជាងសូន្យ។ នេះជារឿងធម្មតា ហើយកើតឡើងដោយសារ **ssh** បង្កើត X server "proxy" មួយនៅលើម៉ាស៊ីន server សម្រាប់បញ្ជូនបន្តការតភ្ជាប់តាមឆានែលដែលបានអ៊ិនគ្រីប។

#### ឧទាហរណ៍

```bash
ssh -X user@server.example.com 'echo $DISPLAY'
```

បង្ហាញតម្លៃដូចជា `localhost:10.0` ដែលជា proxy display ដែល ssh បង្កើតនៅលើ server។

**ssh** ក៏នឹងរៀបចំទិន្នន័យ Xauthority នៅលើម៉ាស៊ីន server ដោយស្វ័យប្រវត្តិដែរ។ សម្រាប់គោលបំណងនេះ វានឹងបង្កើត authorization cookie ចៃដន្យ រក្សាទុកវាក្នុង Xauthority នៅលើ server ហើយផ្ទៀងផ្ទាត់ថាការតភ្ជាប់ដែលបានបញ្ជូនបន្តណាមួយមាន cookie នេះ ហើយជំនួសវាដោយ cookie ពិតប្រាកដពេលការតភ្ជាប់ត្រូវបានបើក។ authentication cookie ពិតប្រាកដមិនដែលត្រូវបានផ្ញើទៅម៉ាស៊ីន server ទេ (ហើយគ្មាន cookie ណាត្រូវបានផ្ញើជាអត្ថបទធម្មតាទេ)។

#### ឧទាហរណ៍

```bash
ssh -X user@server.example.com 'xauth list'
```

បង្ហាញ cookie ចៃដន្យដែល ssh បានដាក់នៅលើ server មិនមែន cookie ពិតនៃ display របស់អ្នកទេ។

ប្រសិនបើអថេរ `ForwardAgent` ត្រូវបានកំណត់ជា "yes" (ឬមើលការពិពណ៌នារបស់ option `-A` និង `-a` ខាងលើ) ហើយអ្នកប្រើកំពុងប្រើ authentication agent នោះការតភ្ជាប់ទៅ agent នឹងត្រូវបញ្ជូនបន្តទៅខាងម៉ាស៊ីនពីចម្ងាយដោយស្វ័យប្រវត្តិ។

#### ឧទាហរណ៍

```bash
ssh -A user@server.example.com 'ssh-add -l'
```

រាយ key ពី agent មូលដ្ឋានរបស់អ្នក ពីលើ server ដែលបញ្ជាក់ថា agent forwarding ដំណើរការ។

## VERIFYING HOST KEYS — ការផ្ទៀងផ្ទាត់ Host Key

ពេលតភ្ជាប់ទៅ server ជាលើកដំបូង fingerprint នៃ public key របស់ server ត្រូវបានបង្ហាញដល់អ្នកប្រើ (លើកលែងតែ option `StrictHostKeyChecking` ត្រូវបានបិទ)។ fingerprint អាចកំណត់បានដោយប្រើ ssh-keygen(1)៖

```
$ ssh-keygen -l -f /etc/ssh/ssh_host_rsa_key
```

ប្រសិនបើ fingerprint ត្រូវបានស្គាល់រួចហើយ វាអាចប្រៀបធៀបបាន ហើយ key អាចទទួលយក ឬបដិសេធ។ ប្រសិនបើមានតែ fingerprint ចាស់ (MD5) សម្រាប់ server នោះ option `-E` របស់ ssh-keygen(1) អាចប្រើដើម្បីបន្ទាប algorithm fingerprint ឱ្យត្រូវគ្នា។

#### ឧទាហរណ៍

```bash
ssh-keygen -l -f /etc/ssh/ssh_host_ed25519_key.pub
ssh-keygen -l -E md5 -f /etc/ssh/ssh_host_ed25519_key.pub
```

ដំណើរការនៅលើ server (តាម console ឬផ្លូវដែលទុកចិត្ត) ដើម្បីទទួលបាន fingerprint SHA256 និង MD5 សម្រាប់ប្រៀបធៀបជាមួយអ្វីដែល ssh បង្ហាញពេលតភ្ជាប់លើកដំបូង។

ដោយសារការលំបាកក្នុងការប្រៀបធៀប host key ដោយគ្រាន់តែមើលខ្សែអក្សរ fingerprint ក៏មានការគាំទ្រការប្រៀបធៀប host key ដោយមើលរូបភាព ដោយប្រើ random art។ ដោយកំណត់ option `VisualHostKey` ជា "yes" ក្រាហ្វិក ASCII តូចមួយនឹងត្រូវបង្ហាញរាល់ពេលចូល server មិនថា session ខ្លួនវាជាអន្តរកម្ម ឬមិនមែនទេ។ ដោយរៀនចាំលំនាំដែល server ដែលស្គាល់បង្កើត អ្នកប្រើអាចដឹងយ៉ាងងាយថា host key បានផ្លាស់ប្តូរ ពេលលំនាំខុសគ្នាទាំងស្រុងត្រូវបានបង្ហាញ។ ប៉ុន្តែដោយសារលំនាំទាំងនេះមិនមានន័យតែមួយច្បាស់លាស់ លំនាំដែលមើលទៅស្រដៀងនឹងលំនាំដែលចាំ គ្រាន់តែផ្តល់ប្រូបាប៊ីលីតេខ្ពស់ថា host key នៅដដែល មិនមែនជាភស្តុតាងធានាទេ។

#### ឧទាហរណ៍

```bash
ssh -o VisualHostKey=yes user@server.example.com
```

បង្ហាញ random art របស់ host key មុនពេលចូល។

ដើម្បីទទួលបានបញ្ជី fingerprint រួមជាមួយ random art សម្រាប់គ្រប់ម៉ាស៊ីនដែលស្គាល់ អាចប្រើបន្ទាត់ពាក្យបញ្ជាខាងក្រោម៖

```
$ ssh-keygen -lv -f ~/.ssh/known_hosts
```

ប្រសិនបើ fingerprint មិនស្គាល់ មានវិធីសាស្ត្រផ្ទៀងផ្ទាត់ជំនួសមួយទៀត៖ fingerprint SSH ដែលផ្ទៀងផ្ទាត់ដោយ DNS។ resource record (RR) បន្ថែមមួយ គឺ SSHFP ត្រូវបានបន្ថែមទៅ zonefile ហើយ client ដែលកំពុងតភ្ជាប់អាចប្រៀបធៀប fingerprint ជាមួយ fingerprint របស់ key ដែលត្រូវបានបង្ហាញ។

ក្នុងឧទាហរណ៍នេះ យើងកំពុងតភ្ជាប់ client ទៅ server "host.example.com"។ SSHFP resource record គួរត្រូវបានបន្ថែមទៅ zonefile សម្រាប់ host.example.com ជាមុនសិន៖

```
$ ssh-keygen -r host.example.com.
```

បន្ទាត់លទ្ធផលនឹងត្រូវបន្ថែមទៅ zonefile។ ដើម្បីពិនិត្យថា zone កំពុងឆ្លើយតបសំណួរ fingerprint៖

```
$ dig -t SSHFP host.example.com
```

ជាចុងក្រោយ client តភ្ជាប់៖

```
$ ssh -o "VerifyHostKeyDNS ask" host.example.com
[...]
Matching host key fingerprint found in DNS.
Are you sure you want to continue connecting (yes/no)?
```

មើល option `VerifyHostKeyDNS` ក្នុង ssh_config(5) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
ssh -o VerifyHostKeyDNS=yes user@server.example.com
```

ទទួលយក host key ដោយស្វ័យប្រវត្តិពេល fingerprint ត្រូវនឹង SSHFP record ក្នុង DNS ដែលបានការពារដោយ DNSSEC។

## SSH-BASED VIRTUAL PRIVATE NETWORKS — VPN ផ្អែកលើ SSH

**ssh** មានការគាំទ្រការធ្វើ tunnel Virtual Private Network (VPN) ដោយប្រើ network pseudo-device tun(4) ដែលអនុញ្ញាតឱ្យបណ្តាញពីរត្រូវបានភ្ជាប់គ្នាដោយសុវត្ថិភាព។ option កំណត់រចនាសម្ព័ន្ធ `PermitTunnel` ក្នុង sshd_config(5) គ្រប់គ្រងថាតើ server គាំទ្ររឿងនេះឬអត់ និងនៅកម្រិតណា (traffic layer 2 ឬ 3)។

ឧទាហរណ៍ខាងក្រោមនឹងភ្ជាប់បណ្តាញ client 10.0.50.0/24 ជាមួយបណ្តាញពីចម្ងាយ 10.0.99.0/24 ដោយប្រើការតភ្ជាប់ point-to-point ពី 10.1.1.1 ទៅ 10.1.1.2 ប្រសិនបើ SSH server ដែលដំណើរការលើ gateway ទៅបណ្តាញពីចម្ងាយ នៅ 192.168.1.15 អនុញ្ញាត។

នៅលើ client៖

```
# ssh -f -w 0:1 192.168.1.15 true
# ifconfig tun0 10.1.1.1 10.1.1.2 netmask 255.255.255.252
# route add 10.0.99.0/24 10.1.1.2
```

នៅលើ server៖

```
# ifconfig tun1 10.1.1.2 10.1.1.1 netmask 255.255.255.252
# route add 10.0.50.0/24 10.1.1.1
```

#### ឧទាហរណ៍

```bash
grep -i '^PermitTunnel' /etc/ssh/sshd_config
ping -c 3 10.1.1.2
```

នៅលើ server ពិនិត្យថា `PermitTunnel` ត្រូវបានកំណត់ជា `yes` ឬ `point-to-point` ហើយនៅលើ client ពិនិត្យថា tunnel ដំណើរការ ក្រោយពីបានដំណើរការពាក្យបញ្ជាខាងលើ។

ការចូលប្រើរបស់ client អាចកែសម្រួលឱ្យល្អិតជាងនេះតាមឯកសារ `/root/.ssh/authorized_keys` (មើលខាងក្រោម) និង option `PermitRootLogin` របស់ server។ ធាតុខាងក្រោមនឹងអនុញ្ញាតការតភ្ជាប់លើ device tun(4) 1 ពីអ្នកប្រើ "jane" និងលើ tun device 2 ពីអ្នកប្រើ "john" ប្រសិនបើ `PermitRootLogin` ត្រូវបានកំណត់ជា "forced-commands-only"៖

```
tunnel="1",command="sh /etc/netstart tun1" ssh-rsa ... jane
tunnel="2",command="sh /etc/netstart tun2" ssh-rsa ... john
```

ដោយសារការរៀបចំផ្អែកលើ SSH មាន overhead ច្រើនគួរសម វាប្រហែលជាសមស្របជាងសម្រាប់ការរៀបចំបណ្តោះអាសន្ន ដូចជាសម្រាប់ VPN ឥតខ្សែ។ VPN ដែលអចិន្ត្រៃយ៍ជាងគួរប្រើឧបករណ៍ដូចជា ipsecctl(8) និង isakmpd(8)។

## ENVIRONMENT — អថេរបរិស្ថាន

**ssh** ជាធម្មតានឹងកំណត់អថេរបរិស្ថានខាងក្រោម៖

### `DISPLAY`

អថេរ `DISPLAY` បង្ហាញទីតាំងរបស់ X11 server។ វាត្រូវបានកំណត់ដោយស្វ័យប្រវត្តិដោយ **ssh** ឱ្យចង្អុលទៅតម្លៃទម្រង់ "hostname:n" ដែល "hostname" បង្ហាញម៉ាស៊ីនដែល shell ដំណើរការ ហើយ `n` ជាចំនួនគត់ ≥ 1។ **ssh** ប្រើតម្លៃពិសេសនេះដើម្បីបញ្ជូនបន្តការតភ្ជាប់ X11 តាមឆានែលសុវត្ថិភាព។ ជាធម្មតាអ្នកប្រើមិនគួរកំណត់ `DISPLAY` ដោយផ្ទាល់ទេ ព្រោះវានឹងធ្វើឱ្យការតភ្ជាប់ X11 គ្មានសុវត្ថិភាព (ហើយនឹងតម្រូវឱ្យអ្នកប្រើចម្លង authorization cookie ដែលត្រូវការដោយដៃ)។

### `HOME` / `LOGNAME` / `MAIL` / `PATH` / `USER`

`HOME` ត្រូវបានកំណត់ជាផ្លូវទៅថតផ្ទះរបស់អ្នកប្រើ។

`LOGNAME` ជាសទិសន័យនៃ `USER` ដែលកំណត់សម្រាប់ភាពត្រូវគ្នាជាមួយប្រព័ន្ធដែលប្រើអថេរនេះ។

`MAIL` ត្រូវបានកំណត់ជាផ្លូវទៅប្រអប់សំបុត្ររបស់អ្នកប្រើ។

`PATH` ត្រូវបានកំណត់ជា `PATH` លំនាំដើម ដូចដែលបានបញ្ជាក់ពេល compile **ssh**។

`USER` ត្រូវបានកំណត់ជាឈ្មោះអ្នកប្រើដែលកំពុងចូល។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com 'echo "$USER $HOME"; echo "$PATH"'
```

បង្ហាញតម្លៃដែល session ពីចម្ងាយទទួលបាន។ `PATH` ក្នុង session មិនអន្តរកម្មអាចខ្លីជាង `PATH` ក្នុង login shell ធម្មតា ដែលពន្យល់ពីមូលហេតុដែលពាក្យបញ្ជាខ្លះ "រកមិនឃើញ" ពេលប្រើ `ssh host command`។

### `SSH_ASKPASS`

ប្រសិនបើ **ssh** ត្រូវការ passphrase វានឹងអាន passphrase ពី terminal បច្ចុប្បន្ន ប្រសិនបើវាត្រូវបានដំណើរការពី terminal។ ប្រសិនបើ **ssh** គ្មាន terminal ភ្ជាប់ជាមួយវា ប៉ុន្តែ `DISPLAY` និង `SSH_ASKPASS` ត្រូវបានកំណត់ វានឹងប្រតិបត្តិកម្មវិធីដែលបញ្ជាក់ដោយ `SSH_ASKPASS` ហើយបើកបង្អួច X11 ដើម្បីអាន passphrase។ វាមានប្រយោជន៍ជាពិសេសពេលហៅ **ssh** ពី `.xsession` ឬ script ពាក់ព័ន្ធ។ (ចំណាំថានៅលើម៉ាស៊ីនខ្លះ ប្រហែលជាចាំបាច់ត្រូវបញ្ជូន input ពី `/dev/null` ដើម្បីឱ្យវាដំណើរការ។)

### `SSH_ASKPASS_REQUIRE`

អនុញ្ញាតឱ្យគ្រប់គ្រងបន្ថែមលើការប្រើកម្មវិធី askpass។ ប្រសិនបើអថេរនេះត្រូវបានកំណត់ជា "never" នោះ **ssh** នឹងមិនព្យាយាមប្រើវាទេ។ ប្រសិនបើកំណត់ជា "prefer" នោះ **ssh** នឹងចូលចិត្តប្រើកម្មវិធី askpass ជំនួសឱ្យ TTY ពេលសួរពាក្យសម្ងាត់។ ជាចុងក្រោយ ប្រសិនបើអថេរត្រូវបានកំណត់ជា "force" នោះកម្មវិធី askpass នឹងត្រូវប្រើសម្រាប់ការបញ្ចូល passphrase ទាំងអស់ ដោយមិនគិតថា `DISPLAY` ត្រូវបានកំណត់ឬអត់។

#### ឧទាហរណ៍

```bash
SSH_ASKPASS=/usr/local/bin/my-askpass SSH_ASKPASS_REQUIRE=force ssh-add ~/.ssh/id_ed25519 < /dev/null
```

ឱ្យ `my-askpass` (ឧ. script ដែលអាន passphrase ពី keychain) ផ្តល់ passphrase ជំនួសឱ្យការវាយក្នុង terminal។

### `SSH_AUTH_SOCK`

បង្ហាញផ្លូវរបស់ Unix-domain socket ដែលប្រើដើម្បីទំនាក់ទំនងជាមួយ agent។

#### ឧទាហរណ៍

```bash
echo "$SSH_AUTH_SOCK"
SSH_AUTH_SOCK=~/.1password/agent.sock ssh user@server.example.com
```

បន្ទាត់ទីមួយពិនិត្យថា agent ណាមួយកំពុងដំណើរការ។ បន្ទាត់ទីពីរប្រើ agent ផ្សេង (ឧ. agent របស់ password manager) សម្រាប់ពាក្យបញ្ជាមួយនេះ។

### `SSH_CONNECTION`

បង្ហាញចុង client និងចុង server នៃការតភ្ជាប់។ អថេរមានតម្លៃបួនដែលបំបែកដោយដកឃ្លា៖ អាសយដ្ឋាន IP របស់ client, លេខ port របស់ client, អាសយដ្ឋាន IP របស់ server និងលេខ port របស់ server។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com 'echo $SSH_CONNECTION'
```

បង្ហាញអ្វីមួយដូចជា `198.51.100.7 52314 203.0.113.10 22` ដែលប្រាប់ពី IP សាធារណៈដែល server ឃើញអ្នក។

### `SSH_ORIGINAL_COMMAND`

អថេរនេះមានបន្ទាត់ពាក្យបញ្ជាដើម ប្រសិនបើ forced command ត្រូវបានប្រតិបត្តិ។ វាអាចប្រើដើម្បីទាញយក argument ដើម។

#### ឧទាហរណ៍

```
command="/usr/local/bin/backup-only" ssh-ed25519 AAAA... backup@laptop
```

ក្នុង `authorized_keys` នៅលើ server key នេះតែងតែដំណើរការ `backup-only` ហើយ script នោះអាន `$SSH_ORIGINAL_COMMAND` ដើម្បីដឹងថា client បានស្នើពាក្យបញ្ជាអ្វី រួចសម្រេចថាអនុញ្ញាតឬអត់។

### `SSH_TTY`

អថេរនេះត្រូវបានកំណត់ជាឈ្មោះ tty (ផ្លូវទៅ device) ដែលភ្ជាប់ជាមួយ shell ឬពាក្យបញ្ជាបច្ចុប្បន្ន។ ប្រសិនបើ session បច្ចុប្បន្នគ្មាន tty អថេរនេះមិនត្រូវបានកំណត់ទេ។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com 'echo "${SSH_TTY:-no tty}"'
ssh -t user@server.example.com 'echo "${SSH_TTY:-no tty}"'
```

បន្ទាត់ទីមួយបង្ហាញ `no tty`។ បន្ទាត់ទីពីរបង្ហាញអ្វីមួយដូចជា `/dev/pts/0`។

### `SSH_TUNNEL`

កំណត់ដោយជម្រើសដោយ sshd(8) ឱ្យមានឈ្មោះ interface ដែលបានកំណត់ ប្រសិនបើការបញ្ជូនបន្ត tunnel ត្រូវបានស្នើដោយ client។

### `SSH_USER_AUTH`

កំណត់ដោយជម្រើសដោយ sshd(8) អថេរនេះអាចមានផ្លូវទៅឯកសារដែលរាយបញ្ជីវិធីសាស្ត្រផ្ទៀងផ្ទាត់ដែលបានប្រើដោយជោគជ័យពេល session ត្រូវបានបង្កើត រួមទាំង public key ណាមួយដែលបានប្រើ។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com 'cat "$SSH_USER_AUTH"'
```

បង្ហាញថាអ្នកបានចូលដោយ key មួយណា (ទាមទារ `ExposeAuthInfo yes` នៅក្នុង sshd_config)។

### `TZ`

អថេរនេះត្រូវបានកំណត់ដើម្បីបង្ហាញតំបន់ពេលវេលាបច្ចុប្បន្ន ប្រសិនបើវាត្រូវបានកំណត់ពេល daemon ត្រូវបានចាប់ផ្តើម (មានន័យថា daemon បញ្ជូនតម្លៃនេះទៅការតភ្ជាប់ថ្មី)។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com 'echo "${TZ:-unset}"; date'
```

ពិនិត្យថា session ពីចម្ងាយប្រើតំបន់ពេលវេលាអ្វី។

លើសពីនេះ **ssh** អាន `~/.ssh/environment` ហើយបន្ថែមបន្ទាត់ទម្រង់ "VARNAME=value" ទៅបរិស្ថាន ប្រសិនបើឯកសារនោះមាន ហើយអ្នកប្រើត្រូវបានអនុញ្ញាតឱ្យផ្លាស់ប្តូរបរិស្ថានរបស់ខ្លួន។ សម្រាប់ព័ត៌មានបន្ថែម សូមមើល option `PermitUserEnvironment` ក្នុង sshd_config(5)។

#### ឧទាហរណ៍

```bash
echo 'EDITOR=vim' >> ~/.ssh/environment
```

ដំណើរការនៅលើ server៖ រាល់ session ថ្មីនឹងមាន `EDITOR=vim` ប្រសិនបើ server កំណត់ `PermitUserEnvironment yes`។

## FILES — ឯកសារ

### `~/.rhosts`

ឯកសារនេះប្រើសម្រាប់ការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីន (មើលខាងលើ)។ នៅលើម៉ាស៊ីនខ្លះ ឯកសារនេះប្រហែលជាត្រូវអាចអានបានដោយគ្រប់គ្នា ប្រសិនបើថតផ្ទះរបស់អ្នកប្រើនៅលើ partition NFS ពីព្រោះ sshd(8) អានវាជា root។ លើសពីនេះ ឯកសារនេះត្រូវតែជាកម្មសិទ្ធិរបស់អ្នកប្រើ ហើយមិនត្រូវមានសិទ្ធិសរសេរសម្រាប់អ្នកផ្សេងទេ។ សិទ្ធិដែលណែនាំសម្រាប់ម៉ាស៊ីនភាគច្រើនគឺ អាន/សរសេរសម្រាប់អ្នកប្រើ ហើយអ្នកផ្សេងមិនអាចចូលប្រើបាន។

### `~/.shosts`

ឯកសារនេះប្រើតាមរបៀបដូចគ្នាទាំងស្រុងនឹង `.rhosts` ប៉ុន្តែអនុញ្ញាតការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីន ដោយមិនអនុញ្ញាតការចូលដោយ rlogin/rsh។

#### ឧទាហរណ៍

```bash
echo 'client.example.com user' > ~/.shosts
chmod 600 ~/.shosts
```

ដំណើរការនៅលើ server៖ អនុញ្ញាត `user` មកពី `client.example.com` ឱ្យចូលដោយ host-based authentication។

### `~/.ssh/`

ថតនេះជាទីតាំងលំនាំដើមសម្រាប់ព័ត៌មានកំណត់រចនាសម្ព័ន្ធ និងការផ្ទៀងផ្ទាត់ទាំងអស់ជាក់លាក់សម្រាប់អ្នកប្រើ។ មិនមានតម្រូវការទូទៅក្នុងការរក្សាមាតិកាទាំងមូលនៃថតនេះជាការសម្ងាត់ទេ ប៉ុន្តែសិទ្ធិដែលណែនាំគឺ អាន/សរសេរ/ប្រតិបត្តិសម្រាប់អ្នកប្រើ ហើយអ្នកផ្សេងមិនអាចចូលប្រើបាន។

#### ឧទាហរណ៍

```bash
chmod 700 ~/.ssh
```

កំណត់សិទ្ធិដែលណែនាំសម្រាប់ថត។

### `~/.ssh/authorized_keys`

រាយបញ្ជី public key (ECDSA, Ed25519, RSA) ដែលអាចប្រើដើម្បីចូលជាអ្នកប្រើនេះ។ ទម្រង់នៃឯកសារនេះត្រូវបានពិពណ៌នាក្នុងទំព័រ manual sshd(8)។ ឯកសារនេះមិនរសើបខ្លាំងទេ ប៉ុន្តែសិទ្ធិដែលណែនាំគឺ អាន/សរសេរសម្រាប់អ្នកប្រើ ហើយអ្នកផ្សេងមិនអាចចូលប្រើបាន។

#### ឧទាហរណ៍

```bash
chmod 600 ~/.ssh/authorized_keys
```

ដំណើរការនៅលើ server ពេល key មិនដំណើរការ ដោយសារសិទ្ធិឯកសារធូរពេក។

### `~/.ssh/config`

នេះជាឯកសារកំណត់រចនាសម្ព័ន្ធសម្រាប់អ្នកប្រើម្នាក់ៗ។ ទម្រង់ឯកសារ និង option កំណត់រចនាសម្ព័ន្ធត្រូវបានពិពណ៌នាក្នុង ssh_config(5)។ ដោយសារលទ្ធភាពនៃការរំលោភបំពាន ឯកសារនេះត្រូវតែមានសិទ្ធិតឹងរ៉ឹង៖ អាន/សរសេរសម្រាប់អ្នកប្រើ ហើយអ្នកផ្សេងមិនអាចសរសេរបាន។

#### ឧទាហរណ៍

```
Host web
    HostName server.example.com
    User user
    Port 2222
    IdentityFile ~/.ssh/id_ed25519
```

បន្ទាប់ពីបន្ថែម block នេះ ហើយ `chmod 600 ~/.ssh/config` រួច `ssh web` ស្មើនឹង `ssh -p 2222 -i ~/.ssh/id_ed25519 user@server.example.com`។

### `~/.ssh/environment`

មាននិយមន័យបន្ថែមសម្រាប់អថេរបរិស្ថាន មើល ENVIRONMENT ខាងលើ។

### `~/.ssh/id_ecdsa` / `~/.ssh/id_ecdsa_sk` / `~/.ssh/id_ed25519` / `~/.ssh/id_ed25519_sk` / `~/.ssh/id_mldsa44_ed25519` / `~/.ssh/id_rsa`

មាន private key សម្រាប់ការផ្ទៀងផ្ទាត់។ ឯកសារទាំងនេះមានទិន្នន័យរសើប ហើយគួរអាចអានបានដោយអ្នកប្រើ ប៉ុន្តែអ្នកផ្សេងមិនអាចចូលប្រើបាន (អាន/សរសេរ/ប្រតិបត្តិ)។ **ssh** នឹងគ្រាន់តែមិនអើពើឯកសារ private key ប្រសិនបើអ្នកផ្សេងអាចចូលប្រើវាបាន។ អាចបញ្ជាក់ passphrase ពេលបង្កើត key ដែលនឹងត្រូវប្រើដើម្បីអ៊ិនគ្រីបផ្នែករសើបនៃឯកសារនេះដោយប្រើ AES-128។

#### ឧទាហរណ៍

```bash
chmod 600 ~/.ssh/id_ed25519
ssh-keygen -p -f ~/.ssh/id_ed25519
```

បន្ទាត់ទីមួយជួសជុលកំហុស "UNPROTECTED PRIVATE KEY FILE"។ បន្ទាត់ទីពីរបន្ថែម ឬប្តូរ passphrase របស់ key។

### `~/.ssh/id_ecdsa.pub` / `~/.ssh/id_ecdsa_sk.pub` / `~/.ssh/id_ed25519.pub` / `~/.ssh/id_ed25519_sk.pub` / `~/.ssh/id_mldsa44_ed25519.pub` / `~/.ssh/id_rsa.pub`

មាន public key សម្រាប់ការផ្ទៀងផ្ទាត់។ ឯកសារទាំងនេះមិនរសើបទេ ហើយអាច (ប៉ុន្តែមិនចាំបាច់) អានបានដោយគ្រប់គ្នា។

#### ឧទាហរណ៍

```bash
cat ~/.ssh/id_ed25519.pub
```

ចម្លងលទ្ធផលទៅដាក់ក្នុង GitHub ឬ `authorized_keys` របស់ server។

### `~/.ssh/known_hosts`

មានបញ្ជី host key សម្រាប់គ្រប់ម៉ាស៊ីនដែលអ្នកប្រើបានចូល ដែលមិនទាន់មានក្នុងបញ្ជី host key ដែលស្គាល់សម្រាប់ប្រព័ន្ធទាំងមូល។ មើល sshd(8) សម្រាប់ព័ត៌មានលម្អិតបន្ថែមអំពីទម្រង់នៃឯកសារនេះ។

#### ឧទាហរណ៍

```bash
ssh-keygen -F server.example.com
ssh-keyscan server.example.com >> ~/.ssh/known_hosts
```

បន្ទាត់ទីមួយស្វែងរក key របស់ម៉ាស៊ីនក្នុងឯកសារ។ បន្ទាត់ទីពីរបន្ថែម key ជាមុន (ឧ. ក្នុង CI) ប៉ុន្តែត្រូវផ្ទៀងផ្ទាត់ fingerprint ផងដែរ។

### `~/.ssh/rc`

ពាក្យបញ្ជាក្នុងឯកសារនេះត្រូវបានប្រតិបត្តិដោយ **ssh** ពេលអ្នកប្រើចូល មុនពេល shell (ឬពាក្យបញ្ជា) របស់អ្នកប្រើត្រូវបានចាប់ផ្តើម។ មើលទំព័រ manual sshd(8) សម្រាប់ព័ត៌មានបន្ថែម។

#### ឧទាហរណ៍

```bash
echo 'logger "ssh login: $USER from ${SSH_CONNECTION%% *}"' > ~/.ssh/rc
```

ដំណើរការនៅលើ server៖ កត់ត្រាការចូលនីមួយៗទៅ syslog។

### `/etc/hosts.equiv`

ឯកសារនេះសម្រាប់ការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីន (មើលខាងលើ)។ វាគួរអាចសរសេរបានដោយ root ប៉ុណ្ណោះ។

### `/etc/shosts.equiv`

ឯកសារនេះប្រើតាមរបៀបដូចគ្នាទាំងស្រុងនឹង `hosts.equiv` ប៉ុន្តែអនុញ្ញាតការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីន ដោយមិនអនុញ្ញាតការចូលដោយ rlogin/rsh។

#### ឧទាហរណ៍

```bash
echo 'client.example.com' | sudo tee -a /etc/shosts.equiv
```

ដំណើរការនៅលើ server៖ ទុកចិត្តអ្នកប្រើទាំងអស់ (លើកលែង root) មកពី `client.example.com` ដែលមានឈ្មោះដូចគ្នា។

### `/etc/ssh/ssh_config`

ឯកសារកំណត់រចនាសម្ព័ន្ធសម្រាប់ប្រព័ន្ធទាំងមូល។ ទម្រង់ឯកសារ និង option កំណត់រចនាសម្ព័ន្ធត្រូវបានពិពណ៌នាក្នុង ssh_config(5)។

#### ឧទាហរណ៍

```bash
grep -v '^#' /etc/ssh/ssh_config | grep .
```

មើលការកំណត់ដែលអនុវត្តចំពោះអ្នកប្រើទាំងអស់លើម៉ាស៊ីននេះ។

### `/etc/ssh/ssh_host_ecdsa_key` / `/etc/ssh/ssh_host_ed25519_key` / `/etc/ssh/ssh_host_mldsa44_ed25519_key` / `/etc/ssh/ssh_host_rsa_key`

ឯកសារទាំងនេះមានផ្នែក private នៃ host key ហើយត្រូវបានប្រើសម្រាប់ការផ្ទៀងផ្ទាត់ផ្អែកលើម៉ាស៊ីន។

#### ឧទាហរណ៍

```bash
sudo ssh-keygen -l -f /etc/ssh/ssh_host_ed25519_key
```

បង្ហាញ fingerprint របស់ host key ម៉ាស៊ីននេះ។

### `/etc/ssh/ssh_known_hosts`

បញ្ជី host key ដែលស្គាល់សម្រាប់ប្រព័ន្ធទាំងមូល។ ឯកសារនេះគួរត្រូវបានរៀបចំដោយអ្នកគ្រប់គ្រងប្រព័ន្ធ ឱ្យមាន public host key នៃម៉ាស៊ីនទាំងអស់ក្នុងស្ថាប័ន។ វាគួរអាចអានបានដោយគ្រប់គ្នា។ មើល sshd(8) សម្រាប់ព័ត៌មានលម្អិតបន្ថែមអំពីទម្រង់នៃឯកសារនេះ។

#### ឧទាហរណ៍

```bash
ssh-keyscan -t ed25519 server.example.com | sudo tee -a /etc/ssh/ssh_known_hosts
```

បន្ថែម host key របស់ server សម្រាប់អ្នកប្រើទាំងអស់នៅលើម៉ាស៊ីននេះ បន្ទាប់ពីផ្ទៀងផ្ទាត់ fingerprint រួច។

### `/etc/ssh/sshrc`

ពាក្យបញ្ជាក្នុងឯកសារនេះត្រូវបានប្រតិបត្តិដោយ **ssh** ពេលអ្នកប្រើចូល មុនពេល shell (ឬពាក្យបញ្ជា) របស់អ្នកប្រើត្រូវបានចាប់ផ្តើម។ មើលទំព័រ manual sshd(8) សម្រាប់ព័ត៌មានបន្ថែម។

## EXIT STATUS — ស្ថានភាពចាកចេញ

**ssh** ចាកចេញដោយស្ថានភាពចាកចេញរបស់ពាក្យបញ្ជាពីចម្ងាយ ឬដោយ 255 ប្រសិនបើមានកំហុសកើតឡើង។

#### ឧទាហរណ៍

```bash
ssh user@server.example.com 'test -f /etc/nginx/nginx.conf'
case $? in
  0)   echo "file exists" ;;
  255) echo "ssh failed to connect" ;;
  *)   echo "file missing" ;;
esac
```

ក្នុង script បំបែកកំហុសរបស់ ssh (255) ពីលទ្ធផលរបស់ពាក្យបញ្ជាពីចម្ងាយ។

## SEE ALSO — មើលផងដែរ

scp(1), sftp(1), ssh-add(1), ssh-agent(1), ssh-keygen(1), ssh-keyscan(1), tun(4), ssh_config(5), ssh-keysign(8), sshd(8)

## STANDARDS — ស្តង់ដារ

- S. Lehtinen and C. Lonvick, *The Secure Shell (SSH) Protocol Assigned Numbers*, RFC 4250, January 2006.
- T. Ylonen and C. Lonvick, *The Secure Shell (SSH) Protocol Architecture*, RFC 4251, January 2006.
- T. Ylonen and C. Lonvick, *The Secure Shell (SSH) Authentication Protocol*, RFC 4252, January 2006.
- T. Ylonen and C. Lonvick, *The Secure Shell (SSH) Transport Layer Protocol*, RFC 4253, January 2006.
- T. Ylonen and C. Lonvick, *The Secure Shell (SSH) Connection Protocol*, RFC 4254, January 2006.
- J. Schlyter and W. Griffin, *Using DNS to Securely Publish Secure Shell (SSH) Key Fingerprints*, RFC 4255, January 2006.
- F. Cusack and M. Forssen, *Generic Message Exchange Authentication for the Secure Shell Protocol (SSH)*, RFC 4256, January 2006.
- J. Galbraith and P. Remaker, *The Secure Shell (SSH) Session Channel Break Extension*, RFC 4335, January 2006.
- M. Bellare, T. Kohno, and C. Namprempre, *The Secure Shell (SSH) Transport Layer Encryption Modes*, RFC 4344, January 2006.
- B. Harris, *Improved Arcfour Modes for the Secure Shell (SSH) Transport Layer Protocol*, RFC 4345, January 2006.
- M. Friedl, N. Provos, and W. Simpson, *Diffie-Hellman Group Exchange for the Secure Shell (SSH) Transport Layer Protocol*, RFC 4419, March 2006.
- J. Galbraith and R. Thayer, *The Secure Shell (SSH) Public Key File Format*, RFC 4716, November 2006.
- D. Stebila and J. Green, *Elliptic Curve Algorithm Integration in the Secure Shell Transport Layer*, RFC 5656, December 2009.
- A. Perrig and D. Song, *Hash Visualization: a New Technique to improve Real-World Security*, 1999, International Workshop on Cryptographic Techniques and E-Commerce (CrypTEC '99).

## AUTHORS — អ្នកនិពន្ធ

OpenSSH ជាកម្មវិធីដែលបានមកពី ssh 1.2.12 ដើម និងឥតគិតថ្លៃ ដែលចេញផ្សាយដោយ Tatu Ylonen។ Aaron Campbell, Bob Beck, Markus Friedl, Niels Provos, Theo de Raadt និង Dug Song បានលុបកំហុសជាច្រើន បន្ថែមមុខងារថ្មីៗឡើងវិញ ហើយបានបង្កើត OpenSSH។ Markus Friedl បានរួមចំណែកការគាំទ្រ SSH protocol កំណែ 1.5 និង 2.0។

