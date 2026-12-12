# Syntax for running hetemp
* **create**: Creates a new template file, storing it in AppData if you are on windows. (Currently there is no support for Linux).
* **new**: Loads a template from one that was previously created with `hetemp create <filename>`.
* **new_local**: Loads a template from a file in local directory.
## Backus Naur Form
``` BNF
<he_temp> ::= he_temp <command>

<command> ::= <create> | <new> | <new_local>

<create> ::= create <filename>
<new> ::= new <filename>
<new_local> ::= new_local <filename>
```
# Syntax for creating templates
To create new templates you utilize `.xml` files.
## Creating new Files
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <file name="main.cpp">
#include &lt;iostream&gt;
int main() {
    std::cout &lt;&lt; "Hello, World!";
}
    </file>
</TemplateCommand>
``` 
## Creating new Directory
The **name** attribute is the name of the directory being created, while any file you put inside, will correspond to a file inside the directory.
``` xml
<TemplateCommand>
    <list>
        <dir name="src">
            <file name="main.cpp">
#include &lt;iostream&gt;
int main() {
    std::cout &lt;&lt; "Hello, World!";
}
            </file>
            <file name="file.hpp">
#pragma once
int some_func();
            </file>
        </dir>
    </list>
</TemplateCommand>
```
## Running a Command
All commands run here, must be on path, or an error will pop up.
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <run>
        g++ ./src/main.cpp -o build/main.exe
    </run>
</TemplateCommand>
```
## Adding User Input
The **id** attribute can be used in any future `<file>` and `<run>` options, to paste user input in the text section by using the `@name_in_id` syntax.

``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <input id="project_name" >
            Here you put some stuff you want to say to the user.
        </input>
        <file name="file.txt" >
            man put some template @project_name
        </file>
    </list>
</TemplateCommand>
```
## Adding User Options
Using `<match>` allows you to create a list of user options to select from. Every `<case>` is an option, and you can select a `var` for each case which can be used as a `dependency` for any consequent commands. A dependency will only run if the `var` is present/selected.
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <match>
            <case var="case1">
                Case 1
            </case>
            <case var="case2">
                Case 2
            </case>
            <case var="case3">
                Case 3
            </case>
        </match>
        <dir name="directory" dependency="case1">
            
        </dir>
    </list>
</TemplateCommand>
```
# Example
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <dir name="src">
            <file name="main.cpp">
#include &lt;iostream&gt;
int main() {
    std::cout &lt;&lt; "Hello, World!";
}
            </file>
        </dir>
        <dir name="build">
            <run>
                g++ ./src/main.cpp -o build/main.exe
            </run>
        </dir>
    </list>
</TemplateCommand>
```